use crate::Result;
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::Value;
fn protect(mut input: Vec<u8>, seal: bool) -> Result<Vec<u8>> {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::{Foundation::LocalFree, Security::Cryptography::*};
    let src = CRYPT_INTEGER_BLOB {
        pbData: input.as_mut_ptr(),
        cbData: input.len().try_into().map_err(|_| "DPAPI length")?,
    };
    let mut dst = CRYPT_INTEGER_BLOB::default();
    // SAFETY: DPAPI borrows the input only for this call and returns a LocalAlloc buffer.
    unsafe {
        let ok = if seal {
            CryptProtectData(
                &src,
                null(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut dst,
            )
        } else {
            CryptUnprotectData(
                &src,
                null_mut(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut dst,
            )
        };
        if ok == 0 || dst.pbData.is_null() {
            return Err(crate::error());
        }
        let bytes = std::slice::from_raw_parts(dst.pbData, dst.cbData as usize).to_vec();
        LocalFree(dst.pbData.cast());
        Ok(bytes)
    }
}
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, fs, io::Write, path::Path};

#[derive(Debug, Clone, Copy, PartialEq, Default, Deserialize, Serialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}
#[derive(Debug, Clone, Copy, PartialEq, Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    #[default]
    Both,
    Hover,
    Drag,
}
impl Scope {
    fn both(&self) -> bool {
        *self == Self::Both
    }
}
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Filter {
    #[serde(default, skip_serializing_if = "Scope::both")]
    pub scope: Scope,
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adaptive: Option<[f64; 4]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugin: Option<tabbi_sdk::Plugin>,
    pub value: f64,
    pub enabled: bool,
}
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Profile {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub extensions: Vec<Extension>,
    pub name: String,
    pub device: String,
    pub app: String,
    pub mode: String,
    pub competitive: bool,
    pub wheel: bool,
    pub otd_geometry: bool,
    pub bypass: bool,
    pub monitor: String,
    pub tablet: Rect,
    pub display: Rect,
    #[serde(default)]
    pub anchor: Rect,
    pub rotation: f64,
    pub lock_aspect: bool,
    #[serde(default)]
    pub tablet_ratio: bool,
    #[serde(default)]
    pub display_ratio: bool,
    #[serde(default)]
    pub display_rotation: f64,
    pub limit: bool,
    pub clip: bool,
    pub disable_pressure: bool,
    pub disable_tilt: bool,
    pub sensitivity_x: f64,
    pub sensitivity_y: f64,
    pub reset_ms: u64,
    pub threshold: f64,
    pub curve: [f64; 5],
    pub tip: String,
    pub buttons: Vec<String>,
    pub aux: Vec<String>,
    pub filters: Vec<Filter>,
}
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Extension {
    #[serde(default = "on")]
    pub enabled: bool,
    pub id: String,
    #[serde(rename = "type")]
    pub class: String,
    #[serde(default)]
    pub settings: serde_json::Value,
    #[serde(default)]
    pub button: u8,
}
fn on() -> bool {
    true
}

impl Profile {
    pub fn has_extensions(&self) -> bool {
        self.extensions.iter().any(|e| e.enabled)
    }
    pub fn osu() -> Self {
        Self {
            name: "osu! / Competitive Mode".into(),
            competitive: true,
            ..Self::default()
        }
    }
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            extensions: vec![],
            name: "Desktop".into(),
            device: String::new(),
            app: String::new(),
            mode: "absolute".into(),
            competitive: false,
            wheel: true,
            otd_geometry: false,
            bypass: false,
            monitor: String::new(),
            tablet: Rect::default(),
            display: Rect::default(),
            anchor: Rect::default(),
            rotation: 0.,
            lock_aspect: false,
            tablet_ratio: false,
            display_ratio: false,
            display_rotation: 0.,
            limit: false,
            clip: true,
            disable_pressure: false,
            disable_tilt: false,
            sensitivity_x: 10.,
            sensitivity_y: 10.,
            reset_ms: 100,
            threshold: 1.,
            curve: [0., 0.25, 0.5, 0.75, 1.],
            tip: "left".into(),
            buttons: vec!["right".into(), "middle".into()],
            aux: vec![],
            filters: vec![],
        }
    }
}
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Area {
    pub name: String,
    pub tablet: Rect,
    pub display: Rect,
    #[serde(default)]
    pub anchor: Rect,
    pub rotation: f64,
    pub monitor: String,
    pub lock_aspect: bool,
    #[serde(default)]
    pub tablet_ratio: bool,
    #[serde(default)]
    pub display_ratio: bool,
    #[serde(default)]
    pub display_rotation: f64,
    pub favorite: bool,
}
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Config {
    #[serde(default)]
    pub hotkeys: bool,
    #[serde(default)]
    pub lock_game: bool,
    #[serde(default)]
    pub areas: Vec<Area>,
    pub version: u32,
    #[serde(default)]
    pub osu_preset_seen: bool,
    #[serde(default)]
    pub log_level: crate::journal::Level,
    pub language: String,
    pub theme: String,
    pub advanced: bool,
    #[serde(default)]
    pub diagnostic: bool,
    #[serde(default)]
    pub updates: Updates,
    pub welcome: bool,
    pub enabled: bool,
    pub auto_profile: bool,
    pub active: String,
    pub profiles: Vec<Profile>,
    #[serde(default)]
    pub favorites: Vec<String>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Updates {
    pub repo: String,
    pub beta: bool,
    pub auto: bool,
    pub notifications: bool,
    pub sync: bool,
}
impl Default for Updates {
    fn default() -> Self {
        Self {
            repo: "XSYTYS/Tabbi".into(),
            beta: false,
            auto: true,
            notifications: true,
            sync: true,
        }
    }
}
impl Default for Config {
    fn default() -> Self {
        Self {
            version: 1,
            hotkeys: false,
            lock_game: false,
            areas: vec![],
            osu_preset_seen: true,
            log_level: Default::default(),
            language: "auto".into(),
            theme: "system".into(),
            advanced: false,
            diagnostic: false,
            updates: Default::default(),
            welcome: true,
            enabled: false,
            auto_profile: false,
            active: "Desktop".into(),
            profiles: vec![
                Profile::default(),
                Profile {
                    name: "Draw".into(),
                    mode: "ink".into(),
                    buttons: vec!["right".into(), "".into()],
                    ..Default::default()
                },
                Profile {
                    name: "Play".into(),
                    lock_aspect: true,
                    ..Default::default()
                },
                Profile::osu(),
            ],
            favorites: vec![],
        }
    }
}
pub fn binding(s: &str) -> Option<u16> {
    match s {
        "" => Some(0),
        "left" => Some(1),
        "right" => Some(2),
        "middle" => Some(3),
        "back" => Some(4),
        "forward" => Some(5),
        _ => s
            .strip_prefix("key:")?
            .parse::<u16>()
            .ok()
            .filter(|v| (8..=254).contains(v)),
    }
}
fn valid_anchor(a: Rect) -> bool {
    valid_area(a, false) && (a.w == 0. || a.w >= 1. && a.h >= 1.)
}
fn valid_area(a: Rect, tablet: bool) -> bool {
    let max = if tablet { 5000. } else { 100000. };
    let min = if tablet { 0. } else { -max };
    (min..=max).contains(&a.x)
        && (min..=max).contains(&a.y)
        && ((a.w == 0. && a.h == 0.)
            || ((0.001..=max).contains(&a.w) && (0.001..=max).contains(&a.h)))
}
pub(crate) fn replace_file(path: &std::path::Path, data: &[u8]) -> std::io::Result<()> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    // Never truncate an existing path, including a stale hard link. Replace
    // the destination atomically only after the new contents reach disk.
    let mut tmp;
    let mut retries = 16;
    let mut file = loop {
        tmp = path.with_extension(format!(
            "{}.{}.tmp",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        match fs::File::create_new(&tmp) {
            Ok(f) => break f,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && retries > 0 => retries -= 1,
            Err(e) => return Err(e),
        }
    };
    let written = file.write_all(data).and_then(|_| file.sync_all());
    drop(file);
    let result = written.and_then(|_| fs::rename(&tmp, path));
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}
impl Config {
    // Retire only the untouched, inactive preset. A customized or selected
    // profile becomes an ordinary profile with its bindings and area intact.
    pub fn decode(value: Value) -> Result<Self> {
        let retired: Vec<usize> = value["profiles"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
            .filter_map(|(i, p)| (p["fair_play"] == true).then_some(i))
            .collect();
        let mut c: Self = serde_json::from_value(value).map_err(|e| e.to_string())?;
        if c.updates.repo.is_empty() {
            c.updates.repo = Updates::default().repo;
        }
        let original = Profile {
            name: "osu! Fair Play".into(),
            tip: String::new(),
            buttons: vec![],
            ..Profile::osu()
        };
        for i in retired.into_iter().rev() {
            if c.profiles[i] == original && c.active != original.name && c.profiles.len() > 1 {
                c.profiles.remove(i);
                continue;
            }
            c.profiles[i].wheel = false;
            if c.profiles[i]
                .name
                .trim()
                .eq_ignore_ascii_case(&original.name)
            {
                let name = (1..)
                    .map(|k| format!("Tablet {k}"))
                    .find(|n| !c.profiles.iter().any(|p| p.name == *n))
                    .unwrap();
                if c.active == c.profiles[i].name {
                    c.active.clone_from(&name);
                }
                c.profiles[i].name = name;
            }
        }
        Ok(c)
    }
    // Upgrade old on-disk settings once without changing selection or bindings.
    // Once saved, a user deletion stays deleted.
    pub fn upgrade_presets(&mut self) {
        if self.osu_preset_seen {
            return;
        }
        self.osu_preset_seen = true;
        let preset = Profile::osu();
        if self
            .profiles
            .iter()
            .any(|p| p.device.is_empty() && p.app.is_empty())
            && self.profiles.len() < 64
            && !self
                .profiles
                .iter()
                .any(|p| p.name == preset.name || p.competitive)
        {
            self.profiles.push(preset);
            if self.validate().is_err() {
                self.profiles.pop();
            }
        }
    }
    pub fn validate(&self) -> Result<()> {
        if self.updates.repo.len() > 150
            || !self
                .updates
                .repo
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"._-/".contains(&c))
            || self.areas.len() > 64
            || self.areas.iter().any(|a| {
                a.name.trim().is_empty()
                    || a.name.chars().count() > 80
                    || a.name.chars().any(char::is_control)
                    || a.monitor.len() > 256
                    || !valid_area(a.tablet, true)
                    || !valid_area(a.display, false)
                    || !valid_anchor(a.anchor)
                    || !(-360.0..=360.0).contains(&a.display_rotation)
                    || !(-360.0..=360.0).contains(&a.rotation)
            })
            || self.version != 1
            || self.profiles.is_empty()
            || self.profiles.len() > 64
            || !self.profiles.iter().any(|p| p.name == self.active)
            || ![
                "auto", "en", "ru", "fr", "de", "es", "pt-BR", "zh-CN", "ja", "ko", "vi",
            ]
            .contains(&self.language.as_str())
            || !["light", "system", "dark"].contains(&self.theme.as_str())
            || self.favorites.len() > 128
            || self.favorites.iter().any(|s| s.len() > 128)
            || serde_json::to_vec(self).map_err(|e| e.to_string())?.len() > 192 * 1024
        {
            return Err("Invalid Tabbi v1 configuration".into());
        }
        let mut names = HashSet::new();
        for p in &self.profiles {
            if p.extensions.len() > 8
                || p.extensions.iter().any(|e| {
                    e.id.len() != 64
                        || !e
                            .id
                            .bytes()
                            .all(|v| v.is_ascii_hexdigit() && !v.is_ascii_lowercase())
                        || e.class.is_empty()
                        || e.class.len() > 256
                        || e.button > 32
                        || !(e.settings.is_object()
                            || e.settings.is_array()
                            || e.settings.is_null())
                })
            {
                return Err("OTD extension".into());
            }
            if p.name.trim().is_empty()
                || p.name.chars().count() > 80
                || !names.insert(&p.name)
                || p.device.len() > 240
                || p.app.len() > 520
                || p.monitor.len() > 256
                || ![&p.name, &p.device, &p.app, &p.monitor]
                    .iter()
                    .all(|s| !s.chars().any(char::is_control))
                || !matches!(p.mode.as_str(), "ink" | "absolute" | "relative")
                || !valid_area(p.tablet, true)
                || !valid_area(p.display, false)
                || !valid_anchor(p.anchor)
                || !(-360.0..=360.0).contains(&p.display_rotation)
                || !(-360.0..=360.0).contains(&p.rotation)
                || !(1..=10000).contains(&p.reset_ms)
                || ![p.sensitivity_x, p.sensitivity_y]
                    .iter()
                    .all(|x| (0.01..=1000.).contains(x))
                || !(0.0..=100.).contains(&p.threshold)
                || !p.curve.iter().all(|v| (0.0..=1.0).contains(v))
                || p.buttons.len() > 32
                || p.aux.len() > 64
                || std::iter::once(&p.tip)
                    .chain(&p.buttons)
                    .chain(&p.aux)
                    .any(|s| binding(s).is_none())
                || p.filters.len() > 12
                || p.filters.iter().any(|f| {
                    if p.mode == "relative"
                        && f.enabled
                        && matches!(f.kind.as_str(), "KuuubeRaw" | "KuuubeSmooth")
                    {
                        return true;
                    }
                    if let Some([strength, mult, x, y]) = f.adaptive {
                        return f.plugin.is_some()
                            || f.kind != "Devocub"
                            || !(0.0..=50.).contains(&strength)
                            || !(0.0..=10000.).contains(&mult)
                            || !(0.0..=100.).contains(&x)
                            || !(-100.0..=100.).contains(&y)
                            || !(0.0..=1000.).contains(&f.value);
                    }
                    (match &f.plugin {
                        Some(plugin) => !plugin.valid() || f.kind != format!("@{}", plugin.id),
                        None => !matches!(
                            f.kind.as_str(),
                            "smooth"
                                | "deadzone"
                                | "interpolate"
                                | "chatter"
                                | "smooth_ms"
                                | "Hawku"
                                | "KuuubeRaw"
                                | "KuuubeSmooth"
                                | "HawkuV1"
                        ),
                    }) || !(0.0..=if matches!(f.kind.as_str(), "smooth_ms" | "HawkuV1") {
                        1100.
                    } else if f.kind == "Hawku" {
                        1000.
                    } else {
                        100.
                    })
                        .contains(&f.value)
                })
            {
                return Err(format!("Invalid profile: {}", p.name));
            }
        }
        Ok(())
    }
    pub fn select(&self, device: &str, exe: &str) -> Option<&Profile> {
        let valid = |p: &&Profile| p.device.is_empty() || p.device == device;
        self.profiles
            .iter()
            .filter(valid)
            .find(|p| self.auto_profile && !exe.is_empty() && p.app.eq_ignore_ascii_case(exe))
            .or_else(|| {
                self.profiles
                    .iter()
                    .filter(valid)
                    .find(|p| p.name == self.active)
            })
            .or_else(|| {
                self.profiles
                    .iter()
                    .filter(valid)
                    .find(|p| p.device == device && p.app.is_empty())
            })
            .or_else(|| {
                self.profiles
                    .iter()
                    .filter(valid)
                    .find(|p| p.device.is_empty() && p.app.is_empty())
            })
    }
    pub fn history(dir: &Path) -> Vec<u64> {
        let mut ids: Vec<_> = fs::read_dir(dir.join("history"))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|f| {
                let v = f.file_name().into_string().ok()?;
                v.strip_suffix(".json")?.parse::<u64>().ok()
            })
            .collect();
        ids.sort_unstable_by(|a, b| b.cmp(a));
        ids
    }
    pub fn restore(dir: &Path, id: u64) -> Result<Self> {
        let mut config = read(&dir.join("history").join(format!("{id}.json")))?;
        config.enabled = false;
        Ok(config)
    }
    pub fn save(&self, dir: &Path) -> Result<()> {
        self.validate()?;
        let mut stored = serde_json::to_value(self).map_err(|e| e.to_string())?;
        for p in stored["profiles"].as_array_mut().ok_or("profiles")? {
            if let Some(ext) = p.as_object_mut().unwrap().remove("extensions") {
                let bytes = serde_json::to_vec(&ext).map_err(|e| e.to_string())?;
                p["extensions_dpapi"] = Value::String(STANDARD.encode(protect(bytes, true)?));
            }
        }
        let data = serde_json::to_vec_pretty(&stored).map_err(|e| e.to_string())?;
        if data.len() > 1024 * 1024 {
            return Err("1 MiB".into());
        }
        let write = || -> std::io::Result<()> {
            fs::create_dir_all(dir)?;
            let dest = dir.join("settings.json");
            if read(&dest).is_ok() {
                let previous = fs::read(&dest)?;
                replace_file(&dir.join("settings.bak"), &previous)?;
                // Optional snapshots must never prevent an emergency pause.
                let folder = dir.join("history");
                let id = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_micros();
                if fs::create_dir_all(&folder).is_ok()
                    && replace_file(&folder.join(format!("{id}.json")), &previous).is_ok()
                {
                    for old in Self::history(dir).into_iter().skip(12) {
                        let _ = fs::remove_file(folder.join(format!("{old}.json")));
                    }
                }
            }
            replace_file(&dest, &data)
        };
        write().map_err(|e| e.to_string())
    }
    pub fn previous(dir: &Path) -> Result<Self> {
        let mut c = read(&dir.join("settings.bak"))?;
        c.enabled = false;
        Ok(c)
    }
    pub fn safe(&mut self) {
        self.enabled = false;
        self.auto_profile = false;
        self.hotkeys = false;
        for p in &mut self.profiles {
            p.extensions.clear();
            p.bypass = true;
        }
    }
    pub fn load(dir: &Path) -> Result<Self> {
        let dest = dir.join("settings.json");
        let backup = dir.join("settings.bak");
        if !dest.exists() && !backup.exists() {
            return Ok(Self::default());
        }
        read(&dest).or_else(|_| {
            let mut c = read(&backup)?;
            c.enabled = false;
            c.welcome = true;
            Ok(c)
        })
    }
}
fn read(path: &Path) -> Result<Config> {
    if fs::metadata(path).map_err(|e| e.to_string())?.len() > 1024 * 1024 {
        return Err("1 MiB".into());
    }
    let buf = fs::read(path).map_err(|e| e.to_string())?;
    let mut stored: Value = serde_json::from_slice(&buf).map_err(|e| e.to_string())?;
    let mut locked = false;
    for p in stored["profiles"].as_array_mut().ok_or("profiles")? {
        if let Some(encoded) = p.get("extensions_dpapi") {
            let value = encoded
                .as_str()
                .and_then(|s| STANDARD.decode(s).ok())
                .and_then(|b| protect(b, false).ok())
                .and_then(|data| serde_json::from_slice::<Value>(&data).ok());
            if let Some(v) = value {
                p["extensions"] = v
            } else {
                p["extensions"] = serde_json::json!([]);
                locked = true;
            }
        }
    }
    let mut c = Config::decode(stored)?;
    if locked {
        c.enabled = false;
        c.welcome = true;
    }
    c.validate()?;
    c.upgrade_presets();
    Ok(c)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stale_temp_links_are_not_overwritten() {
        let dir = std::env::temp_dir().join(format!("tabbi-links-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let other = dir.join("keep");
        fs::write(&other, b"untouched").unwrap();
        fs::hard_link(&other, dir.join("settings.new")).unwrap();
        fs::hard_link(&other, dir.join("backup.new")).unwrap();
        Config::default().save(&dir).unwrap();
        Config::default().save(&dir).unwrap();
        assert_eq!(fs::read(other).unwrap(), b"untouched");
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn recover() {
        let dir = std::env::temp_dir().join(format!("tabbi-test-{}", std::process::id()));
        let mut c = Config {
            enabled: true,
            ..Default::default()
        };
        c.save(&dir).unwrap();
        c.theme = "dark".into();
        c.save(&dir).unwrap();
        fs::write(dir.join("settings.json"), "{").unwrap();
        let loaded = Config::load(&dir).unwrap();
        assert!(!loaded.enabled);
        assert_eq!(loaded.theme, "system");
        fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn legacy_play_and_user_deletion_survive_upgrade() {
        let mut old = serde_json::to_value(Config::default()).unwrap();
        old["active"] = "Play".into();
        old.as_object_mut().unwrap().remove("osu_preset_seen");
        let list = old["profiles"].as_array_mut().unwrap();
        list.pop();
        for p in list {
            p.as_object_mut().unwrap().remove("competitive");
        }
        let mut cfg: Config = serde_json::from_value(old).unwrap();
        let original = cfg.profiles.clone();
        cfg.upgrade_presets();
        assert_eq!(&cfg.profiles[..3], original);
        assert_eq!(cfg.active, "Play");
        assert!(!cfg.enabled);
        let osu = cfg.profiles.pop().unwrap();
        assert!(osu.competitive && osu.filters.is_empty() && osu.mode == "absolute");
        let mut saved: Config = serde_json::from_slice(&serde_json::to_vec(&cfg).unwrap()).unwrap();
        saved.upgrade_presets();
        assert_eq!(saved.profiles, original);
        saved.osu_preset_seen = false;
        for p in &mut saved.profiles {
            p.device = "only".into();
        }
        saved.upgrade_presets();
        assert!(saved.select("other", "").is_none());
    }
    #[test]
    fn retired_preset_migration_is_lossless_and_idempotent() {
        let mut v = serde_json::to_value(Config::default()).unwrap();
        let name = "osu! Fair Play";
        v["profiles"].as_array_mut().unwrap().push(serde_json::json!({"name":name,"fair_play":true,"competitive":true,"buttons":[],"tip":""}));
        assert_eq!(Config::decode(v.clone()).unwrap(), Config::default());
        v["active"] = name.into();
        let saved = Config::decode(v.clone()).unwrap();
        assert_eq!(saved.active, saved.profiles[4].name);
        assert!(saved.profiles[4].tip.is_empty() && !saved.profiles[4].wheel);
        assert_eq!(
            Config::decode(serde_json::to_value(&saved).unwrap()).unwrap(),
            saved
        );
        v["active"] = "Play".into();
        v["profiles"][4]["rotation"] = 42.into();
        let custom = Config::decode(v).unwrap();
        assert_eq!(custom.profiles[4].rotation, 42.);
        assert!(
            !serde_json::to_string(&custom)
                .unwrap()
                .contains("fair_play")
        );
    }
    #[test]
    fn bounded_history_restores_paused() {
        let dir = std::env::temp_dir().join(format!("tabbi-history-{}", std::process::id()));
        let mut c = Config {
            enabled: true,
            ..Default::default()
        };
        for i in 0..15 {
            c.profiles[0].rotation = i as f64;
            c.save(&dir).unwrap()
        }
        let ids = Config::history(&dir);
        assert_eq!(ids.len(), 12);
        let old = Config::restore(&dir, ids[0]).unwrap();
        assert!(!old.enabled);
        assert_eq!(old.profiles[0].rotation, 13.);
        fs::remove_dir_all(dir).unwrap()
    }
    #[test]
    fn competitive_is_independent_of_filter_selection() {
        let mut c = Config {
            auto_profile: true,
            ..Config::default()
        };
        let p = &mut c.profiles[0];
        p.app = "osu!.exe".into();
        p.extensions.push(Extension {
            enabled: true,
            id: "AB".repeat(32),
            class: "External".into(),
            settings: serde_json::json!({"Amount":1.25}),
            button: 0,
        });
        p.filters.push(Filter {
            kind: "@steady".into(),
            plugin: Some(
                serde_json::from_str(include_str!("../../../examples/steady.json")).unwrap(),
            ),
            adaptive: None,
            scope: Scope::Both,
            value: 10.,
            enabled: true,
        });
        let before = p.clone();
        c.active = Profile::osu().name;
        for mode in [true, false] {
            c.profiles[0].competitive = mode;
            c.validate().unwrap();
            let selected = c.select("x", "osu!.exe").unwrap();
            assert_eq!(selected.extensions, before.extensions);
            assert_eq!(selected.filters, before.filters);
        }
        c.safe();
        assert!(
            !c.enabled
                && c.profiles
                    .iter()
                    .all(|p| p.extensions.is_empty() && p.bypass)
        );
    }
    #[test]
    fn plugin_settings_are_private_and_backups_load_paused() {
        let dir = std::env::temp_dir().join(format!("tabbi-settings-{}", std::process::id()));
        let mut c = Config {
            enabled: true,
            ..Default::default()
        };
        c.profiles[0].extensions.push(Extension {
            enabled: true,
            id: "AB".repeat(32),
            class: "Sample".into(),
            settings: serde_json::json!({"Key":"do-not-publish"}),
            button: 0,
        });
        c.save(&dir).unwrap();
        assert!(
            !fs::read_to_string(dir.join("settings.json"))
                .unwrap()
                .contains("do-not-publish")
        );
        assert_eq!(Config::load(&dir).unwrap(), c);
        c.safe();
        c.save(&dir).unwrap();
        let recovered = Config::previous(&dir).unwrap();
        assert_eq!(
            recovered.profiles[0].extensions[0].settings["Key"],
            "do-not-publish"
        );
        assert!(!recovered.enabled);
        let _ = fs::remove_dir_all(dir);
    }
    #[test]
    fn invalid_key() {
        let mut c = Config::default();
        c.profiles[0].tip = "key:999".into();
        assert!(c.validate().is_err())
    }
}
