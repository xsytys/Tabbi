pub mod updates;
use crate::Result;
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tabbi_protocols::Parser;
type Attr = BTreeMap<String, String>;
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(rename_all = "PascalCase")]
pub struct Model {
    pub name: String,
    pub specifications: Specs,
    pub digitizer_identifiers: Vec<Identifier>,
    #[serde(default)]
    pub auxiliary_device_identifiers: Vec<Identifier>,
    #[serde(default)]
    pub attributes: Attr,
}
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(rename_all = "PascalCase")]
pub struct Specs {
    pub digitizer: Digitizer,
    pub pen: PenSpec,
    pub auxiliary_buttons: Option<Buttons>,
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug)]
#[serde(rename_all = "PascalCase")]
pub struct Digitizer {
    pub width: f64,
    pub height: f64,
    pub max_x: u32,
    pub max_y: u32,
}
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(rename_all = "PascalCase")]
pub struct PenSpec {
    pub max_pressure: u32,
    #[serde(default)]
    pub button_count: u32,
}
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(rename_all = "PascalCase")]
pub struct Buttons {
    pub button_count: u32,
}
#[derive(Clone, PartialEq, Deserialize, Serialize, Debug)]
#[serde(rename_all = "PascalCase")]
pub struct Identifier {
    #[serde(rename = "VendorID")]
    pub vid: u16,
    #[serde(rename = "ProductID")]
    pub pid: u16,
    pub input_report_length: Option<u16>,
    pub output_report_length: Option<u16>,
    pub feature_report_length: Option<u16>,
    pub report_parser: String,
    #[serde(default)]
    pub attributes: Attr,
    #[serde(default)]
    pub device_strings: BTreeMap<u8, String>,
    #[serde(default)]
    pub initialization_strings: Vec<u8>,
    #[serde(default)]
    pub feature_init_report: Vec<String>,
    #[serde(default)]
    pub output_init_report: Vec<String>,
}
pub struct Endpoint {
    pub path: String,
    pub vid: u16,
    pub pid: u16,
    pub input: u16,
    pub output: u16,
    pub feature: u16,
}
pub fn decode(s: &str) -> Result<Vec<u8>> {
    if s.len() > 8192 {
        return Err("report too long".into());
    }
    STANDARD.decode(s).map_err(|e| e.to_string())
}
fn pattern(s: &str) -> Result<(regex::Regex, bool)> {
    // One OTD entry uses an anchored negative lookahead.
    let inverse = s.strip_prefix("^(?!").and_then(|v| v.strip_suffix(')'));
    let pat = inverse.map(|v| format!("^{v}"));
    regex::RegexBuilder::new(pat.as_deref().unwrap_or(s))
        .size_limit(256 * 1024)
        .build()
        .map(|re| (re, inverse.is_some()))
        .map_err(|e| e.to_string())
}
impl Identifier {
    pub fn matches(
        &self,
        e: &Endpoint,
        model: &Model,
        mut string: impl FnMut(u8) -> Option<String>,
    ) -> bool {
        self.vid == e.vid
            && self.pid == e.pid
            && self.input_report_length.is_none_or(|n| n == e.input)
            && self.output_report_length.is_none_or(|n| n == e.output)
            && self.feature_report_length.is_none_or(|n| n == e.feature)
            && self
                .attributes
                .get("WinUsage")
                .or_else(|| model.attributes.get("WinUsage"))
                .is_none_or(|v| e.path.to_lowercase().contains(&format!("&col{v}")))
            && self.device_strings.iter().all(|(&idx, p)| {
                string(idx)
                    .is_some_and(|s| pattern(p).is_ok_and(|(re, invert)| re.is_match(&s) != invert))
            })
    }
}
impl Model {
    pub fn ids(&self) -> impl Iterator<Item = &Identifier> {
        self.digitizer_identifiers
            .iter()
            .chain(&self.auxiliary_device_identifiers)
    }
    pub fn validate(&self) -> Result<()> {
        let d = self.specifications.digitizer;
        if self.name.trim().is_empty()
            || self.name.len() > 240
            || self.digitizer_identifiers.is_empty()
            || d.max_x == 0
            || d.max_y == 0
            || !d.width.is_finite()
            || !d.height.is_finite()
            || d.width <= 0.
            || d.height <= 0.
            || d.width > 5000.
            || d.height > 5000.
            || self.specifications.pen.max_pressure == 0
        {
            return Err(format!("invalid model {}", self.name));
        }
        for id in self.ids() {
            if id.vid == 0 || Parser::new(&id.report_parser).is_none() {
                return Err(id.report_parser.clone());
            }
            for p in id.device_strings.values() {
                pattern(p)?;
            }
            for s in id.feature_init_report.iter().chain(&id.output_init_report) {
                decode(s)?;
            }
        }
        Ok(())
    }
}
pub fn catalog() -> Vec<Model> {
    serde_json::from_slice(include_bytes!(concat!(env!("OUT_DIR"), "/catalog.json")))
        .expect("tested catalog")
}
pub fn custom(json: &str) -> Result<Model> {
    if json.len() > 128 * 1024 {
        return Err("128 KiB".into());
    }
    let model: Model =
        serde_json::from_str(json.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
    if model.specifications.pen.button_count > 32
        || model
            .specifications
            .auxiliary_buttons
            .as_ref()
            .is_some_and(|b| b.button_count > 64)
        || model.name.chars().any(char::is_control)
        || model.ids().count() > 16
    {
        return Err("HID limits".into());
    }
    for id in model.ids() {
        if !id.feature_init_report.is_empty()
            || !id.output_init_report.is_empty()
            || !id.initialization_strings.is_empty()
            || id.input_report_length.is_none_or(|n| n == 0 || n > 4096)
        {
            return Err(
                "custom devices require known report length and read-only initialization".into(),
            );
        }
    }
    model.validate()?;
    Ok(model)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_models() {
        let db = catalog();
        assert_eq!(db.len(), 361);
        assert_eq!(db.iter().map(|m| m.ids().count()).sum::<usize>(), 573);
        for m in &db {
            m.validate().unwrap_or_else(|e| panic!("{} {e}", m.name))
        }
    }
    #[test]
    fn exact_match() {
        let m = catalog()
            .into_iter()
            .find(|m| m.name == "Huion H420")
            .unwrap();
        let mut e = Endpoint {
            vid: 9580,
            pid: 110,
            input: 8,
            output: 0,
            feature: 0,
            path: String::new(),
        };
        let id = &m.digitizer_identifiers[0];
        assert!(!id.matches(&e, &m, |_| None));
        assert!(id.matches(&e, &m, |i| (i == 6).then(|| "H420".into())));
        e.input = 12;
        assert!(!id.matches(&e, &m, |_| Some("H420".into())));
    }
}

#[test]
fn custom_is_read_only() {
    let mut m: serde_json::Value =
        serde_json::from_str(include_str!("../../../devices/Wacom/CTL-472.json")).unwrap();
    assert!(custom(&m.to_string()).is_err());
    for id in m["DigitizerIdentifiers"].as_array_mut().unwrap() {
        id.as_object_mut().unwrap().remove("FeatureInitReport");
    }
    assert!(custom(&m.to_string()).is_ok());
    m["Specifications"]["Pen"]["ButtonCount"] = serde_json::json!(4294967295u32);
    assert!(custom(&m.to_string()).is_err());
}
