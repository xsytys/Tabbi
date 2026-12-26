//! Launch a real copy in an empty portable directory without enabling output.
use serde_json::{Value, json};
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
};
struct Instance(PathBuf);
impl Instance {
    fn call(&self, args: &[&str]) -> Output {
        Command::new(self.0.join("tabbi-cli.exe"))
            .args(args)
            .output()
            .unwrap()
    }
    fn json(&self, args: &[&str]) -> Value {
        let out = self.call(args);
        assert!(
            out.status.success(),
            "{:?} {}",
            args,
            String::from_utf8_lossy(&out.stderr)
        );
        serde_json::from_slice(&out.stdout).unwrap()
    }
}
impl Drop for Instance {
    fn drop(&mut self) {
        let _ = self.call(&["stop"]);
        for _ in 0..25 {
            if fs::remove_dir_all(&self.0).is_ok() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(40))
        }
    }
}
#[test]
fn isolated_daemon_round_trip() {
    let path = std::env::temp_dir().join(format!(
        "Tabbi - проверка {}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&path).unwrap();
    fs::copy(env!("CARGO_BIN_EXE_tabbi-cli"), path.join("tabbi-cli.exe")).unwrap();
    fs::write(path.join("portable.flag"), "").unwrap();
    let app = Instance(path);
    let state = app.json(&["start"]);
    assert_eq!(state["config"]["enabled"], false);
    assert_eq!(state["models"], 361);
    let play = app.json(&["profile", "osu! / Competitive Mode"]);
    assert_eq!(play["config"]["profiles"][3]["competitive"], true);
    assert_eq!(play["config"]["enabled"], false);
    assert_eq!(play["config"]["profiles"][3]["filters"], json!([]));
    assert_eq!(play["config"]["profiles"].as_array().unwrap().len(), 4);
    let mut cfg = play["config"].clone();
    cfg["profiles"][3]["filters"] = json!([{"kind":"@steady","value":70.0,"enabled":true,"plugin":serde_json::from_str::<Value>(include_str!("../../../examples/steady.json")).unwrap()}]);
    let imported = app.0.join("filters.json");
    fs::write(&imported, cfg.to_string()).unwrap();
    assert!(
        app.call(&["import", imported.to_str().unwrap()])
            .status
            .success()
    );
    assert_eq!(
        app.json(&["status"])["config"]["profiles"][3]["filters"][0]["enabled"],
        true
    );
    let changed = app.json(&["profile", "Draw"]);
    assert_eq!(changed["config"]["active"], "Draw");
    assert!(!app.call(&["profile", "unknown"]).status.success());
    assert!(
        !app.call(&["setauxbinding", "Draw", "left", "64"])
            .status
            .success()
    );
    let updated = app.json(&["settabletarea", "Draw", "80", "30", "50", "30", "5"]);
    assert_eq!(updated["config"]["profiles"][1]["tablet"]["x"], 10.);
    let mut c = app.json(&["export"]);
    c["profiles"][1]["filters"] = json!([{"kind":"@steady","value":70.0,"enabled":true,"plugin":serde_json::from_str::<Value>(include_str!("../../../examples/steady.json")).unwrap()}]);
    let preset = app.0.join("profile.json");
    let mut incoming = c.clone();
    incoming["updates"]["repo"] = "foreign/release".into();
    fs::write(&preset, incoming.to_string()).unwrap();
    let imported = app.json(&["import", preset.to_str().unwrap()]);
    assert_eq!(imported["config"], c);
    let diag = app.json(&["diag"]);
    assert!(diag.get("config").is_none());
    assert!(diag["log_dropped"].is_number());
    assert!(diag.get("logs").is_none());
    assert!(diag.get("locked").is_none());
    assert!(
        diag["monitors"]
            .as_array()
            .unwrap()
            .iter()
            .all(|m| m.get("name").is_none())
    );
    let other = app.0.join("other.exe");
    fs::copy(app.0.join("tabbi-cli.exe"), &other).unwrap();
    assert!(
        !Command::new(other)
            .arg("status")
            .output()
            .unwrap()
            .status
            .success()
    );
    for _ in 0..10 {
        assert_eq!(app.json(&["status"])["revision"], imported["revision"])
    }
    assert_eq!(app.json(&["stop"]), true);
    std::thread::sleep(std::time::Duration::from_millis(100));
    let restarted = app.json(&["start"]);
    assert_eq!(restarted["config"], c);
    assert_ne!(restarted["revision"], imported["revision"]);
    assert_eq!(app.json(&["stop"]), true);
    std::thread::sleep(std::time::Duration::from_millis(100));
    let data = app.0.join("data");
    fs::write(data.join("settings.json"), "{").unwrap();
    let recovered = app.json(&["start"]);
    assert_eq!(recovered["config"]["enabled"], false);
    assert_eq!(recovered["config"]["welcome"], true);
    assert_eq!(recovered["config"]["active"], "Draw");
}
