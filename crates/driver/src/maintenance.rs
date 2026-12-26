use crate::{
    Result, bridge,
    config::{Profile, Rect},
    pipeline::{Monitor, Pipeline},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read, Write},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};
use tabbi_protocols::{Parser, Report};

pub fn overlay(key: &str) -> Option<Value> {
    let dir = crate::data_dir();
    let pin = crate::catalog::updates::publisher(&dir).ok()?;
    for ext in ["bundle", "bundle.bak"] {
        let read = || -> Option<Value> {
            let path = dir.join(format!("{key}.{ext}"));
            if path.metadata().ok()?.len() > 3 << 20 {
                return None;
            }
            let raw: Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
            let part = |field: &str| STANDARD.decode(raw[field].as_str()?).ok();
            let content = part("payload")?;
            let release: Value = serde_json::from_slice(
                &crate::catalog::updates::verify(&part("manifest")?, &pin).ok()?,
            )
            .ok()?;
            let group = if release["layout"] == 2 {
                "components"
            } else {
                "files"
            };
            if release["target"] != "win-x64"
                || release["protocol"] != 1
                || release["format"] != "Tabbi.release.1"
                || !release[group][key]["sha256"]
                    .as_str()?
                    .eq_ignore_ascii_case(&bridge::hash(&content).ok()?)
            {
                return None;
            }
            let data: Value = serde_json::from_slice(&content).ok()?;
            match key {
                "filters" => {
                    let plugins: Vec<tabbi_sdk::Plugin> =
                        serde_json::from_value(data.clone()).ok()?;
                    if plugins.len() > 64 || plugins.iter().any(|p| !p.valid()) {
                        return None;
                    }
                }
                "locales" => {
                    if data.as_object()?.values().any(|lang| {
                        lang.as_object().is_none_or(|v| {
                            v.values().any(|s| {
                                s.as_str().is_none_or(|s| {
                                    s.len() > 2048 || s.contains(['<', '>', '"', '&'])
                                })
                            })
                        })
                    }) {
                        return None;
                    }
                }
                _ => return None,
            }
            Some(data)
        };
        if let Some(v) = read() {
            return Some(v);
        }
    }
    None
}

pub fn manage(mut q: Value, mut progress: impl FnMut(Value)) -> Result<Value> {
    let op = q["op"].as_str().ok_or("op")?.to_owned();
    if op == "stress" {
        return stress();
    }
    if !matches!(
        op.as_str(),
        "sync"
            | "packages"
            | "install"
            | "import"
            | "scan"
            | "inspect"
            | "trust"
            | "revoke"
            | "uninstall"
            | "otd-settings"
            | "check"
            | "skip-version"
            | "fetch"
            | "apply"
            | "rollback"
            | "recover"
    ) {
        return Err("Operation".into());
    }
    if matches!(
        op.as_str(),
        "rollback" | "apply" | "install" | "import" | "trust" | "revoke" | "uninstall"
    ) && q["confirm"] != true
    {
        return Err("Confirmation required".into());
    }
    if matches!(op.as_str(), "rollback" | "apply")
        && crate::config::Config::load(&crate::data_dir())?.enabled
    {
        return Err("Pause output before updating".into());
    }
    if matches!(op.as_str(), "check" | "skip-version" | "fetch" | "apply") {
        let config = crate::config::Config::load(&crate::data_dir())?;
        q["installed"] = json!(env!("CARGO_PKG_VERSION"));
        q["channel"] = json!(if config.updates.beta {
            "beta"
        } else {
            "stable"
        });
        q["repo"] = json!(config.updates.repo);
    }
    if q["auto"] == true {
        let dir = crate::data_dir();
        let c = crate::config::Config::load(&dir)?;
        let allowed = (op == "check" && c.updates.auto) || (op == "sync" && c.updates.sync);
        let stamp = dir.join(format!("last-{op}"));
        if !allowed {
            return Ok(json!({"skip":true}));
        }
        if stamp
            .metadata()
            .and_then(|v| v.modified())
            .ok()
            .and_then(|v| v.elapsed().ok())
            .is_some_and(|d| d < Duration::from_secs(86400))
        {
            if op == "check"
                && let Ok(raw) = std::fs::read(dir.join("updates/notice.json"))
                && raw.len() < 1024 * 1024
                && let Ok(v) = serde_json::from_slice::<Value>(&raw)
                && v["installed"] == q["installed"]
                && v["repo"] == q["repo"]
                && v["channel"] == q["channel"]
                && v["available"].as_array().is_some_and(|a| {
                    a.iter().all(|k| {
                        matches!(
                            k.as_str(),
                            Some(
                                "app"
                                    | "catalog"
                                    | "locales"
                                    | "filters"
                                    | "plugins"
                                    | "core"
                                    | "host"
                            )
                        )
                    })
                })
            {
                return Ok(v);
            }
            return Ok(json!({"skip":true}));
        }
        if let Some(dir) = stamp.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(stamp, b"");
    }
    let mut child = match bridge::spawn() {
        Err(_) if op == "recover" => {
            let base = bridge::root()?;
            let dir = base.join(".tabbi-update");
            let id = std::fs::read_to_string(dir.join("pending")).map_err(|e| e.to_string())?;
            if id.len() != 32 || !id.bytes().all(|v| v.is_ascii_hexdigit()) {
                return Err("Transaction".into());
            }
            bridge::spawn_at(
                &dir.join(id).join("old/Tabbi.Service.exe"),
                &base,
                &crate::data_dir(),
            )?
        }
        v => v?,
    };
    let mut stdin = child.stdin.take().unwrap();
    let out = child.stdout.take().unwrap();
    let err = child.stderr.take().unwrap();
    let (tx, rx) = mpsc::sync_channel(4);
    let errors = thread::spawn(move || {
        let mut msg = String::new();
        let _ = err.take(4096).read_to_string(&mut msg);
        msg
    });
    thread::spawn(move || {
        if writeln!(stdin, "{q}").is_err() {
            return;
        }
        drop(stdin);
        for line in BufReader::new(out.take(2 << 20))
            .lines()
            .map_while(|r| r.ok())
        {
            let Ok(v) = serde_json::from_str::<Value>(&line) else {
                break;
            };
            if tx.send(v).is_err() {
                break;
            }
        }
    });
    let timeout = if matches!(op.as_str(), "sync" | "install" | "fetch" | "check") {
        390
    } else if matches!(op.as_str(), "apply" | "rollback") {
        120
    } else {
        20
    };
    let now = Instant::now();
    let mut result = None;
    loop {
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(v) if v.get("progress").is_some() => progress(v),
            Ok(v) => {
                result = v.get("result").cloned();
                // Wait for the RPC process, not EOF from a detached installer.
                if result.as_ref().is_some_and(|r| r["restarting"] == true) {
                    while now.elapsed() <= Duration::from_secs(timeout) {
                        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
                            return result
                                .filter(|_| status.success())
                                .ok_or_else(|| "Update handoff failed".into());
                        }
                        thread::sleep(Duration::from_millis(10));
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                if let Ok(Some(status)) = child.try_wait() {
                    if status.success() {
                        return result.ok_or_else(|| "No service response".into());
                    }
                    return Err(errors.join().unwrap_or_default().trim().to_owned());
                }
                thread::sleep(Duration::from_millis(10))
            }
            _ => {}
        }
        if now.elapsed() > Duration::from_secs(timeout) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Service timeout".into());
        }
    }
}
pub fn stress() -> Result<Value> {
    // This offline benchmark uses one fixed fixture. Keep the full database in the daemon.
    let m: crate::catalog::Model = serde_json::from_str(
        include_str!("../../../devices/Wacom/CTL-472.json").trim_start_matches('\u{feff}'),
    )
    .map_err(|e| e.to_string())?;
    let mut parser = Parser::new(&m.digitizer_identifiers[0].report_parser).ok_or("Parser")?;
    let mut map = Pipeline::new(
        Profile::osu(),
        m.specifications.digitizer,
        m.specifications.pen.max_pressure,
        &[Monitor {
            name: "test".into(),
            rect: Rect {
                w: 1920.,
                h: 1080.,
                ..Default::default()
            },
            primary: true,
        }],
    );
    let mut packet = [2, 192, 0, 0, 0, 0, 0, 0, 0, 0];
    let mut times = Vec::with_capacity(4096);
    let mut sum = 0u64;
    for batch in 0..4160 {
        let t = Instant::now();
        for j in 0..128 {
            let i = batch * 128 + j;
            packet[2..4].copy_from_slice(&((i * 37 % 15000) as u16).to_le_bytes());
            packet[4..6].copy_from_slice(&((i * 13 % 9000) as u16).to_le_bytes());
            let Some(Report::Pen(p)) = parser.parse(std::hint::black_box(&packet)) else {
                return Err("Parse".into());
            };
            let pt = map.map_live(p).ok_or("Map")?;
            sum = sum.rotate_left(5) ^ pt.x.to_bits() ^ pt.y.to_bits();
        }
        if batch >= 64 {
            times.push(t.elapsed().as_nanos() as f64 / 128.)
        }
    }
    times.sort_unstable_by(f64::total_cmp);
    Ok(
        json!({"case":"CTL-472/absolute/v1","version":env!("CARGO_PKG_VERSION"),"reports":4096*128,"batch":128,"digest":format!("{sum:016x}"),"mean":times.iter().sum::<f64>()/4096.,"p50":times[2047],"p95":times[3891],"p99":times[4055],"max":times[4095]}),
    )
}
#[test]
fn reproducible_stress() {
    let a = stress().unwrap();
    let b = stress().unwrap();
    assert_eq!(a["digest"], b["digest"]);
    assert_eq!(a["reports"], 524288);
    assert!(a["p99"].as_f64().unwrap() >= a["p50"].as_f64().unwrap());
}
