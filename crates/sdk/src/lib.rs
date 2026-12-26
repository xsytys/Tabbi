//! Tabbi filter SDK. Programs operate on displacement from the previous output, in mm.
//! The runtime interprets bounded data. It grants no filesystem, network or HID access.
#![forbid(unsafe_code)]
use serde::{Deserialize, Serialize};
pub const API: u32 = 1;
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plugin {
    pub api: u32,
    pub id: String,
    pub version: u32,
    pub steps: Vec<Step>,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    Damp(f64),
    Snap(f64),
    Limit(f64),
    Power(f64),
}
impl Plugin {
    pub fn valid(&self) -> bool {
        self.api == API
            && self.version > 0
            && (1..=48).contains(&self.id.len())
            && self
                .id
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
            && (1..=8).contains(&self.steps.len())
            && self.steps.iter().all(|op| match op {
                Step::Damp(n) => (0.0..=0.98).contains(n),
                Step::Snap(n) => (0.0..=2.0).contains(n),
                Step::Limit(n) => (0.01..=100.0).contains(n),
                Step::Power(n) => (0.25..=4.0).contains(n),
            })
    }
    pub fn encode(&self) -> Result<String, String> {
        if !self.valid() {
            return Err("Invalid Tabbi plugin".into());
        }
        serde_json::to_string_pretty(self).map_err(|e| e.to_string())
    }
    pub fn apply(&self, dx: f64, dy: f64, pressure: f64, strength: f64) -> (f64, f64, f64) {
        let (mut x, mut y, mut p) = (dx, dy, pressure);
        for op in &self.steps {
            match *op {
                Step::Damp(t) => {
                    x *= 1. - t;
                    y *= 1. - t
                }
                Step::Snap(r) => {
                    if x.abs() < r {
                        x = 0.
                    }
                    if y.abs() < r {
                        y = 0.
                    }
                }
                Step::Limit(r) => {
                    let l = (x * x + y * y).sqrt();
                    if l > r {
                        x *= r / l;
                        y *= r / l
                    }
                }
                Step::Power(t) if p != 0. && p != 1. => p = p.powf(t),
                Step::Power(_) => {}
            }
        }
        (
            dx + (x - dx) * strength,
            dy + (y - dy) * strength,
            pressure + (p - pressure) * strength,
        )
    }
}
#[test]
fn bounds() {
    let mut p = Plugin {
        api: API,
        id: "p".into(),
        version: 1,
        steps: vec![Step::Limit(5.), Step::Power(2.)],
    };
    assert_eq!(p.apply(6., 8., 0.5, 1.), (3., 4., 0.25));
    assert!(p.encode().is_ok());
    for power in [0.25, 0.9, 1., 4.] {
        p.steps[1] = Step::Power(power);
        for n in 0..=1024 {
            let pressure = n as f64 / 1024.;
            let expected = pressure + (pressure.powf(power) - pressure) * 0.875;
            assert_eq!(p.apply(0., 0., pressure, 0.875).2, expected);
        }
    }
    p.api += 1;
    assert!(!p.valid());
    p.api = API;
    p.steps.push(Step::Snap(f64::NAN));
    assert!(!p.valid())
}
