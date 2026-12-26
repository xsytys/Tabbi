use crate::{Result, config::*};
use serde_json::Value;
fn area(v: &Value) -> Rect {
    let w = v["Width"].as_f64().unwrap_or_default();
    let h = v["Height"].as_f64().unwrap_or_default();
    Rect {
        x: v["X"].as_f64().unwrap_or(w / 2.) - w / 2.,
        y: v["Y"].as_f64().unwrap_or(h / 2.) - h / 2.,
        w,
        h,
    }
}
fn from_binding(v: &Value, default: &str) -> String {
    if v.is_null() || v["Enable"] == false {
        return String::new();
    }
    if let Some(path) = v["Path"].as_str()
        && !matches!(
            path.rsplit('.').next(),
            Some("MouseBinding" | "KeyBinding" | "AdaptiveBinding" | "WindowsInkButtonHandler")
        )
    {
        return String::new();
    }
    if let Some(settings) = v["Settings"].as_array() {
        for s in settings {
            let Some(key) = s["Value"].as_str() else {
                continue;
            };
            let k = key.to_ascii_lowercase();
            let path = v["Path"].as_str().unwrap_or_default();
            if path.ends_with("AdaptiveBinding") || path.ends_with("WindowsInkButtonHandler") {
                return match k.as_str() {
                    "tip" | "pen tip" | "eraser" => "left",
                    "button 1" | "barrel button 1" => "right",
                    "button 2" | "barrel button 2" => "middle",
                    _ => "",
                }
                .into();
            }
            if path.ends_with("KeyBinding")
                && let Some(code) = match k.as_str() {
                    "tab" => Some(9),
                    "delete" => Some(46),
                    "left" | "leftarrow" => Some(37),
                    "up" | "uparrow" => Some(38),
                    "right" | "rightarrow" => Some(39),
                    "down" | "downarrow" => Some(40),
                    "pageup" => Some(33),
                    "pagedown" => Some(34),
                    "end" => Some(35),
                    "home" => Some(36),
                    "insert" => Some(45),
                    "capslock" => Some(20),
                    "lshift" | "leftshift" => Some(160),
                    "rshift" | "rightshift" => Some(161),
                    "lcontrol" | "leftcontrol" => Some(162),
                    "rcontrol" | "rightcontrol" => Some(163),
                    _ => k
                        .strip_prefix('f')
                        .and_then(|n| n.parse::<u16>().ok())
                        .filter(|n| (1..=24).contains(n))
                        .map(|n| n + 111),
                }
            {
                return format!("key:{code}");
            }
            if matches!(k.as_str(), "left" | "right" | "middle" | "back" | "forward") {
                return k;
            }
            if k.len() == 1 && k.as_bytes()[0].is_ascii_alphanumeric() {
                return format!("key:{}", k.as_bytes()[0].to_ascii_uppercase());
            }
            if let Some(code) = match k.as_str() {
                "space" => Some(32),
                "enter" => Some(13),
                "shift" => Some(16),
                "control" | "ctrl" => Some(17),
                "alt" => Some(18),
                "escape" => Some(27),
                "backspace" => Some(8),
                _ => None,
            } {
                return format!("key:{code}");
            }
        }
    }
    if v["Path"]
        .as_str()
        .is_some_and(|s| s.ends_with("AdaptiveBinding"))
    {
        default.into()
    } else {
        String::new()
    }
}
fn property<'a>(f: &'a Value, name: &str) -> Option<&'a Value> {
    f["Settings"]
        .as_array()?
        .iter()
        .find(|s| s["Property"] == name)?
        .get("Value")
}
fn adapt(f: &Value) -> Option<Filter> {
    let number = |name: &str, default: f64| match property(f, name) {
        None => Some(default),
        Some(v) => v.as_f64().or_else(|| v.as_str()?.parse().ok()),
    };
    let latency = number("Latency", 2.)?;
    if !(0.0..=1000.).contains(&latency) {
        return None;
    }
    // Match the time to 63% / 90% response using report time. There is no
    // extra output timer. Imported stages are pending explicit opt-in.
    let (kind, value, adaptive) = match f["Path"].as_str()? {
        "TabletDriverFilters.Hawku.Smoothing" => ("Hawku", latency, None),
        "Kuuube_s_Chatter_Exterminator.Kuuube_s_CHATTER_EXTERMINATOR_RAW" => (
            "KuuubeRaw",
            number("Chatter_Extermination_Strength", 2.)?,
            None,
        ),
        "Kuuube_s_Chatter_Exterminator.Kuuube_s_CHATTER_EXTERMINATOR_SMOOTH" => (
            "KuuubeSmooth",
            number("Chatter_Extermination_Strength", 6.)?,
            None,
        ),
        "TabletDriverFilters.Devocub.Antichatter" => (
            "Devocub",
            latency,
            Some([
                number("AntichatterStrength", 3.)?,
                number("AntichatterMultiplier", 1.)?,
                number("AntichatterOffsetX", 0.)?,
                number("AntichatterOffsetY", 1.)?,
            ]),
        ),
        _ => return None,
    };
    if kind.starts_with("Kuuube") && !(0.0..=100.).contains(&value) {
        return None;
    }
    Some(Filter {
        scope: Scope::Both,
        kind: kind.into(),
        adaptive,
        value,
        plugin: None,
        enabled: false,
    })
}
pub fn import(text: &str) -> Result<Config> {
    preview(text).map(|p| p.0)
}
pub fn preview(text: &str) -> Result<(Config, Vec<String>)> {
    let mut skipped = Vec::new();
    if text.len() > 512 * 1024 {
        return Err("512 KiB".into());
    }
    let value: Value =
        serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
    let mut c = if let Some(list) = value["Profiles"].as_array() {
        let mut c = Config {
            profiles: vec![],
            ..Default::default()
        };
        if list.len() > 64 {
            return Err("64 profiles".into());
        }
        for v in list {
            let device = v["Tablet"].as_str().ok_or("Tablet")?.to_owned();
            let abs = &v["AbsoluteModeSettings"];
            let rel = &v["RelativeModeSettings"];
            let path = v["OutputMode"]["Path"]
                .as_str()
                .unwrap_or_default()
                .to_ascii_lowercase();
            let mode = if path.contains("relative") {
                "relative"
            } else if path.contains("ink") {
                "ink"
            } else {
                "absolute"
            };
            let mut name = device.chars().take(74).collect::<String>();
            if c.profiles.iter().any(|p| p.name == name) {
                name = format!("{} ({})", name, c.profiles.len() + 1)
            }
            let mut p = Profile {
                name,
                device,
                mode: mode.into(),
                tablet: area(&abs["Tablet"]),
                display: area(&abs["Display"]),
                limit: abs["EnableAreaLimiting"] == true,
                clip: abs["EnableClipping"] != false,
                disable_pressure: v["Bindings"]["DisablePressure"] == true,
                disable_tilt: v["Bindings"]["DisableTilt"] == true,
                // OTD applies this constraint in its editor, not in the output matrix.
                otd_geometry: true,
                tablet_ratio: abs["LockAspectRatio"] == true,
                sensitivity_x: rel["XSensitivity"].as_f64().unwrap_or(10.),
                sensitivity_y: rel["YSensitivity"].as_f64().unwrap_or(10.),
                rotation: if mode == "relative" {
                    &rel["RelativeRotation"]
                } else {
                    &abs["Tablet"]["Rotation"]
                }
                .as_f64()
                .unwrap_or_default(),
                ..Default::default()
            };
            if let Some(s) = rel["RelativeResetDelay"]
                .as_str()
                .and_then(|s| s.strip_prefix("00:00:"))
                .and_then(|s| s.parse::<f64>().ok())
            {
                p.reset_ms = (s * 1000.).round() as u64
            }
            let b = &v["Bindings"];
            p.threshold = b["TipActivationThreshold"].as_f64().unwrap_or(1.);
            if let Some(t) = b.get("TipButton") {
                p.tip = from_binding(t, "left")
            }
            if let Some(a) = b["PenButtons"].as_array() {
                p.buttons = a
                    .iter()
                    .enumerate()
                    .map(|(i, b)| from_binding(b, ["right", "middle"].get(i).unwrap_or(&"")))
                    .collect()
            }
            if let Some(a) = b["AuxButtons"].as_array() {
                p.aux = a.iter().map(|b| from_binding(b, "")).collect()
            }
            for binding in [
                "TipButton",
                "PenButtons",
                "AuxButtons",
                "EraserButton",
                "MouseButtons",
                "WheelBindings",
                "MouseScrollUp",
                "MouseScrollDown",
            ] {
                let v = &b[binding];
                if v.is_null() {
                    continue;
                }
                let values = v
                    .as_array()
                    .map(Vec::as_slice)
                    .unwrap_or_else(|| std::slice::from_ref(v));
                for val in values
                    .iter()
                    .filter(|v| !v.is_null() && v["Enable"] != false)
                {
                    if !matches!(binding, "PenButtons" | "TipButton" | "AuxButtons")
                        || from_binding(val, "").is_empty()
                    {
                        skipped.push(format!(
                            "{binding} · {}",
                            val["Path"].as_str().unwrap_or_default()
                        ));
                    }
                }
            }
            if !path.is_empty()
                && (!path.contains("absolute") && !path.contains("relative")
                    || path.contains("enhanced")
                    || path.contains("ink"))
            {
                skipped.push(format!("{path} → {mode}"))
            }
            if let Some(filters) = v["Filters"].as_array() {
                for f in filters {
                    let path = f["Path"].as_str().unwrap_or("Filter");
                    if let Some(filter) = adapt(f)
                        && p.filters.len() < 12
                    {
                        skipped.push(format!("{path} → {} (○)", filter.kind));
                        p.filters.push(filter);
                    } else {
                        skipped.push(path.to_string())
                    }
                }
            }
            c.profiles.push(p);
        }
        c.active = c.profiles.first().ok_or("Profiles")?.name.clone();
        c
    } else {
        Config::decode(value)?
    };
    c.enabled = false;
    c.hotkeys = false;
    c.upgrade_presets();
    c.validate()?;
    skipped.sort();
    skipped.dedup();
    Ok((c, skipped))
}
#[test]
fn safe_migration() {
    let c=import(r#"{"Profiles":[{"Tablet":"CTL","AbsoluteModeSettings":{"Tablet":{"X":60,"Y":60,"Width":100,"Height":60}},"Bindings":{"TipActivationThreshold":3}}]}"#).unwrap();
    assert_eq!(c.profiles[0].tablet.x, 10.);
    assert_eq!(c.profiles[0].threshold, 3.);
    assert!(!c.enabled);
    assert!(import("{}").is_err());
}

#[test]
fn migration_preview_adapts_supported_filters_and_flags_others() {
    let text = r#"{"Profiles":[{"Tablet":"A","OutputMode":{"Path":"OTD.EnhancedOutputMode.Output.EnhancedWindowsInkAbsoluteMode"},"Filters":[
 {"Path":"TabletDriverFilters.Hawku.Smoothing","Settings":[{"Property":"Latency","Value":2}]},
 {"Path":"TabletDriverFilters.Devocub.Antichatter","Settings":[{"Property":"AntichatterStrength","Value":4.5}]},
 {"Path":"Other.Extension"}],"Bindings":{"PenButtons":[{"Path":"OpenTabletDriver.Desktop.Binding.KeyBinding","Settings":[{"Property":"Key","Value":"F12"}]},{"Path":"OpenTabletDriver.Desktop.Binding.AdaptiveBinding","Settings":[{"Property":"Binding","Value":"Button 2"}]}]}},{"Tablet":"A"}]}"#;
    let (c, notes) = preview(text).unwrap();
    let p = &c.profiles[0];
    assert_eq!(p.mode, "ink");
    assert_eq!(p.buttons, ["key:123", "middle"]);
    assert_eq!(p.filters.len(), 2);
    assert!(p.filters.iter().all(|f| !f.enabled));
    assert_eq!(p.filters[1].adaptive.unwrap()[0], 4.5);
    assert!(!c.enabled && !c.hotkeys);
    assert_eq!(c.profiles[1].name, "A (2)");
    assert!(notes.iter().any(|v| v == "Other.Extension"));
}
