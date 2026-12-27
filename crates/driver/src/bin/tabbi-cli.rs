use serde_json::{Value, json};
use std::{env, fs, process::ExitCode, time::Duration};
use tabbi::{Result, ipc};
use tabbi_protocols::Parser;
fn arg(i: usize) -> Result<String> {
    env::args().nth(i).ok_or("Missing argument".into())
}
fn file(path: &str) -> Result<String> {
    String::from_utf8(tabbi::read_limited(path, 1 << 20)?).map_err(|e| e.to_string())
}
fn rpc(q: Value) -> Result<Value> {
    let mut v = ipc::request(&q)?;
    if v["ok"] == true {
        Ok(v["data"].take())
    } else {
        Err(v["error"].as_str().unwrap_or("IPC").to_owned())
    }
}
fn replay(text: &str, config: &tabbi::config::Config) -> Result<Value> {
    let v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let mut parser = Parser::new(v["parser"].as_str().ok_or("parser")?).ok_or("ReportParser")?;
    let frames = v["frames"].as_array().ok_or("frames")?;
    let mut count = 0;
    let mut pipeline = if let Some(name) = v["model"].as_str() {
        let model = tabbi::catalog::catalog()
            .into_iter()
            .find(|m| m.name == name);
        model
            .map(|model| {
                let profile = config.select(name, "").cloned().unwrap_or_default();
                let specs = model.specifications;
                Ok::<_, String>(tabbi::pipeline::Pipeline::new(
                    profile,
                    specs.digitizer,
                    specs.pen.max_pressure,
                    &tabbi::platform::monitors(),
                ))
            })
            .transpose()?
    } else {
        None
    };
    let epoch = std::time::Instant::now();
    let mut last = 0;
    let mut mapped = 0;
    for f in frames {
        let t = f[0].as_u64().ok_or("Trace timestamp")?;
        if t < last {
            return Err("Trace order".into());
        }
        last = t;
        let now = epoch
            .checked_add(Duration::from_micros(t))
            .ok_or("Trace time range")?;
        let bytes: Vec<u8> = serde_json::from_value(f[1].clone()).map_err(|e| e.to_string())?;
        if bytes.len() > 4096 {
            return Err("HID length".into());
        }
        if let Some(report) = parser.parse(&bytes) {
            let point = match (&mut pipeline, report) {
                (Some(p), tabbi_protocols::Report::Out) => {
                    p.reset();
                    None
                }
                (Some(p), tabbi_protocols::Report::Pen(raw)) => p.map(raw, now),
                _ => None,
            };
            mapped += usize::from(point.is_some());
            println!("{t} {report:?} {point:?}");
            count += 1;
        }
    }
    Ok(json!({"frames":frames.len(),"parsed":count,"mapped":mapped,"output":false}))
}
fn modify(cmd: &str) -> Result<Value> {
    let status = rpc(json!({"cmd":"status"}))?;
    let mut c: tabbi::config::Config =
        serde_json::from_value(status["config"].clone()).map_err(|e| e.to_string())?;
    let target = arg(2)?;
    let id = c
        .profiles
        .iter()
        .position(|p| p.name == target)
        .or_else(|| c.profiles.iter().position(|p| p.device == target))
        .ok_or("Unknown profile or tablet")?;
    let p = &mut c.profiles[id];
    let num = |idx| arg(idx)?.parse::<f64>().map_err(|e| e.to_string());
    let flag = || {
        arg(3)?
            .to_lowercase()
            .parse::<bool>()
            .map_err(|e| e.to_string())
    };
    match cmd {
        "getareas" => {
            return Ok(
                json!({"tablet":p.tablet,"display":p.display,"rotation":p.rotation,"display_rotation":p.display_rotation}),
            );
        }
        "getoutputmode" => return Ok(json!(p.mode)),
        "getsensitivity" => return Ok(json!([p.sensitivity_x, p.sensitivity_y])),
        "getbindings" => return Ok(json!({"tip":p.tip,"pen":p.buttons,"aux":p.aux})),
        "getfilters" => return Ok(json!(p.filters)),
        "getmiscsettings" => return Ok(json!(p)),
        "settabletarea" | "setdisplayarea" => {
            let w = num(3)?;
            let h = num(4)?;
            let area = tabbi::config::Rect {
                x: num(5)? - w / 2.,
                y: num(6)? - h / 2.,
                w,
                h,
            };
            if cmd == "setdisplayarea" {
                p.anchor = Default::default();
                p.display_rotation = if arg(7).is_ok() { num(7)? } else { 0. };
                p.display = area
            } else {
                p.tablet = area;
                p.rotation = if arg(7).is_ok() { num(7)? } else { 0. }
            }
        }
        "maptodisplayindex" => {
            let idx = arg(3)?.parse::<usize>().map_err(|e| e.to_string())?;
            p.monitor = status["monitors"][idx]["name"]
                .as_str()
                .ok_or("Monitor")?
                .into();
            p.anchor = Default::default();
            p.display = Default::default()
        }
        "setsensitivity" => {
            p.sensitivity_x = num(3)?;
            p.sensitivity_y = num(4)?;
            p.rotation = if arg(5).is_ok() { num(5)? } else { 0. }
        }
        "setresettime" => p.reset_ms = arg(3)?.parse::<u64>().map_err(|e| e.to_string())?,
        "setenableclipping" => p.clip = flag()?,
        "setenablearealimiting" => p.limit = flag()?,
        "setlockaspectratio" => p.lock_aspect = flag()?,
        "settipbinding" => {
            p.tip = arg(3)?;
            p.threshold = num(4)?
        }
        "setpenbinding" | "setauxbinding" => {
            let i = arg(4)?.parse::<usize>().map_err(|e| e.to_string())?;
            let (keys, limit) = if cmd == "setpenbinding" {
                (&mut p.buttons, 32)
            } else {
                (&mut p.aux, 64)
            };
            if i >= limit {
                return Err("Button index".into());
            }
            if keys.len() <= i {
                keys.resize(i + 1, String::new())
            }
            keys[i] = arg(3)?;
        }
        "setoutputmode" => {
            let mode = arg(3)?.to_lowercase();
            p.mode = match mode.rsplit('.').next().unwrap_or_default() {
                "absolutemode" | "absolute" => "absolute",
                "relativemode" | "relative" => "relative",
                "windowsink" | "ink" => "ink",
                _ => return Err(mode),
            }
            .into()
        }
        "enabletabletfilters" | "disabletabletfilters" => {
            for f in &mut p.filters {
                f.enabled = cmd == "enabletabletfilters"
            }
        }
        "resettabletfilters" => p.filters.clear(),
        _ => return Err(cmd.to_owned()),
    }
    c.validate()?;
    rpc(json!({"cmd":"save","config":c,"revision":status["revision"]}))
}
fn run() -> Result<Value> {
    tabbi::platform::dpi();
    let cmd = arg(1)
        .unwrap_or_else(|_| "help".into())
        .to_ascii_lowercase();
    match cmd.as_str() {
        "stress" => tabbi::maintenance::stress(),
        "safe-mode" => {
            ipc::ensure_mode(true)?;
            rpc(json!({"cmd":"safe-mode"}))
        }
        "daemon" => {
            tabbi::daemon::run()?;
            Ok(Value::Null)
        }
        "start" => {
            ipc::ensure()?;
            rpc(json!({"cmd":"status"}))
        }
        "stop" | "quit" => rpc(json!({"cmd":"quit"})),
        "status" | "detect" => rpc(json!({"cmd":cmd})),
        "enable" | "pause" => rpc(json!({"cmd":"enable","enabled":cmd=="enable"})),
        "listdisplays" => Ok(json!(tabbi::platform::monitors())),
        "listoutputmodes" => Ok(json!(["absolute", "relative", "ink"])),
        "listfilters" => Ok(json!([
            "smooth",
            "deadzone",
            "interpolate",
            "chatter",
            "smooth_ms",
            "Hawku",
            "HawkuV1",
            "Devocub",
            "KuuubeRaw",
            "KuuubeSmooth"
        ])),
        "listpresets" => Ok(rpc(json!({"cmd":"status"}))?["config"]["profiles"].take()),
        "log" | "getcurrentlog" => Ok(rpc(json!({"cmd":"status"}))?["logs"].take()),
        "catalog-install" => Ok(json!(tabbi::catalog::updates::install(
            &tabbi::data_dir(),
            std::path::Path::new(&arg(2)?)
        )?)),
        "catalog-rollback" => Ok(json!(
            tabbi::catalog::updates::rollback(&tabbi::data_dir())?
        )),
        "conflicts" => Ok(json!(tabbi::platform::conflicts()?)),
        "models" => Ok(json!(
            tabbi::catalog::updates::load(&tabbi::data_dir())
                .0
                .iter()
                .map(|m| &m.name)
                .collect::<Vec<_>>()
        )),
        "profile" | "applypreset" => rpc(json!({"cmd":"profile","name":arg(2)?})),
        "getallsettings" => Ok(rpc(json!({"cmd":"status"}))?["config"].take()),
        "import" | "loadsettings" => {
            let status = rpc(json!({"cmd":"status"}))?;
            rpc(json!({"cmd":"import","text":file(&arg(2)?)?,"revision":status["revision"]}))
        }
        "validate" => Ok(json!(tabbi::migration::import(&file(&arg(2)?)?)?)),
        "validate-device" => Ok(json!(tabbi::catalog::custom(&file(&arg(2)?)?)?.name)),
        "export" | "savesettings" | "diag" | "getdiagnostics" => {
            let v = rpc(
                json!({"cmd":if cmd=="export"||cmd=="savesettings"{"export"}else{"diagnostics"}}),
            )?;
            let text = v.as_str().ok_or("JSON")?;
            if let Ok(path) = arg(2) {
                save(&path, text)?;
                Ok(Value::Null)
            } else {
                serde_json::from_str(text).map_err(|e| e.to_string())
            }
        }
        "record" => {
            let path = arg(2)?;
            let secs = arg(3)?
                .parse::<u64>()
                .map_err(|e| e.to_string())?
                .clamp(1, 30);
            let device = arg(4)
                .unwrap_or_default()
                .parse::<usize>()
                .unwrap_or_default();
            let recording = rpc(json!({"cmd":"record","device":device,"seconds":secs}))?;
            std::thread::sleep(Duration::from_secs(secs));
            let trace = rpc(json!({"cmd":"capture","device":device,"model":recording["model"]}))?;
            save(&path, &trace.to_string())?;
            Ok(json!({"dropped":trace["dropped"]}))
        }
        "replay" => replay(
            &file(&arg(2)?)?,
            &tabbi::config::Config::load(&tabbi::data_dir())?,
        ),
        "help" | "--help" | "-h" => {
            println!(
                "Tabbi {} · Windows x64
daemon [--safe-mode] | start | status | detect | enable | pause | stop | conflicts | stress | safe-mode
catalog-install FILE.p7m | catalog-rollback
models | listdisplays | listoutputmodes | listfilters | listpresets | log
getallsettings | profile NAME | validate FILE | validate-device FILE
import FILE | export [FILE] | diag [FILE] | record FILE SECONDS [INDEX] | replay FILE", env!("CARGO_PKG_VERSION")
            );
            Ok(Value::Null)
        }
        cmd if cmd.starts_with("get")
            || cmd.starts_with("set")
            || matches!(
                cmd,
                "enabletabletfilters"
                    | "disabletabletfilters"
                    | "resettabletfilters"
                    | "maptodisplayindex"
            ) =>
        {
            modify(cmd)
        }
        _ => Err(cmd),
    }
}
fn save(path: &str, v: &str) -> Result<()> {
    use std::io::Write;
    fs::File::create_new(path)
        .and_then(|mut f| f.write_all(v.as_bytes()))
        .map_err(|e| e.to_string())
}
fn main() -> ExitCode {
    match run() {
        Ok(v) => {
            if !v.is_null() {
                println!("{}", serde_json::to_string_pretty(&v).unwrap())
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("Tabbi: {e}");
            ExitCode::FAILURE
        }
    }
}
#[test]
fn replay_is_offline() {
    let v = replay(
        r#"{"parser":"TabletReportParser","frames":[[1,[1,0,10,0,20,0,30,0]],[2,[]]]}"#,
        &Default::default(),
    )
    .unwrap();
    assert_eq!(v["parsed"], 1);
    assert_eq!(v["output"], false);
    let sample = replay(
        include_str!("../../../../examples/trace.json"),
        &Default::default(),
    )
    .unwrap();
    assert_eq!(sample["mapped"], 2);
    assert_eq!(sample["parsed"], 3);
    assert_eq!(sample["output"], false);
}
