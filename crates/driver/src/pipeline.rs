use crate::{
    catalog::Digitizer,
    config::{Profile, Rect, Scope},
};
use serde::Serialize;
use std::time::{Duration, Instant};
use tabbi_protocols::Pen;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Monitor {
    pub name: String,
    #[serde(flatten)]
    pub rect: Rect,
    pub primary: bool,
}
pub fn desktop(m: &[Monitor]) -> Rect {
    let mut a = m.first().map(|d| d.rect).unwrap_or(Rect {
        x: 0.,
        y: 0.,
        w: 1.,
        h: 1.,
    });
    for d in m.iter().skip(1) {
        let b = d.rect;
        let x = a.x.min(b.x);
        let y = a.y.min(b.y);
        a = Rect {
            x,
            y,
            w: (a.x + a.w).max(b.x + b.w) - x,
            h: (a.y + a.h).max(b.y + b.h) - y,
        };
    }
    a
}
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
    pub pressure: f64,
    pub contact: bool,
}
#[derive(Clone, Copy)]
pub enum Rejection {
    Position,
    Pressure,
    Area,
}
#[derive(Default, Clone, Copy)]
pub struct Trace {
    pub breakdown: Option<[u64; 4]>,
    pub rejection: Option<Rejection>,
    pub contact: bool,
    pub screen: Option<[f64; 4]>,
    pub raw: Option<[f64; 2]>,
    pub filtered: Option<[f64; 2]>,
    pub stages: [Option<u64>; 12],
}
enum Operation {
    Timed(f64),
    DistanceWeight { strength: f64, axes: [f64; 4] },
    Adaptive(f64, [f64; 4]),
    Chatter(f64),
    Smooth(f64),
    Interpolate(f64),
    DeadzoneSquared(f64),
    Plugin(tabbi_sdk::Plugin, f64),
}
struct Stage {
    op: Operation,
    scope: Scope,
    index: usize,
    last: (f64, f64),
}

pub struct Pipeline {
    d: Digitizer,
    max_pressure: u32,
    input: Rect,
    output: Rect,
    display_rotation: Option<(f64, f64)>,
    sin: f64,
    sin_y: f64,
    edge: f64,
    cos: f64,
    last: Option<(Instant, f64, f64)>,
    filters: Vec<Stage>,
    relative: Option<(f64, f64)>,
    reset: Duration,
    timed: bool,
    last_drag: bool,
    clip: bool,
    limit: bool,
    threshold: f64,
    disable_pressure: bool,
    curve: [f64; 5],
}
pub fn reference(monitors: &[Monitor], name: &str) -> Rect {
    if !name.is_empty()
        && let Some(m) = monitors
            .iter()
            .find(|m| m.name == name)
            .or_else(|| monitors.iter().find(|m| m.primary))
    {
        return m.rect;
    }
    desktop(monitors)
}
fn rebase(area: Rect, from: Rect, to: Rect) -> Rect {
    if area.w == 0. {
        return to;
    }
    if from.w == 0. || from == to {
        return area;
    }
    Rect {
        x: to.x + (area.x - from.x) * to.w / from.w,
        y: to.y + (area.y - from.y) * to.h / from.h,
        w: area.w * to.w / from.w,
        h: area.h * to.h / from.h,
    }
}
impl Pipeline {
    pub fn areas(&self) -> (Rect, Rect) {
        (self.input, self.output)
    }
    pub fn new(profile: Profile, d: Digitizer, max_pressure: u32, monitors: &[Monitor]) -> Self {
        let target = reference(monitors, &profile.monitor);
        let output = rebase(profile.display, profile.anchor, target);
        let mut input = if profile.tablet.w == 0. {
            Rect {
                x: 0.,
                y: 0.,
                w: d.width,
                h: d.height,
            }
        } else {
            profile.tablet
        };
        if profile.lock_aspect {
            let w = input.w.min(input.h * output.w / output.h);
            let h = input.h.min(input.w * output.h / output.w);
            input.x += (input.w - w) / 2.;
            input.y += (input.h - h) / 2.;
            input.w = w;
            input.h = h;
        }
        let (sin, cos) = match profile.rotation.rem_euclid(360.) {
            0. => (0., 1.),
            90. => (-1., 0.),
            180. => (0., -1.),
            270. => (1., 0.),
            _ => (-profile.rotation).to_radians().sin_cos(),
        };
        // OTD relative mode rotates raw coordinates before applying per-axis resolution.
        let ratio = if profile.otd_geometry && profile.mode == "relative" {
            (d.width / f64::from(d.max_x)) / (d.height / f64::from(d.max_y))
        } else {
            1.
        };
        let filters: Vec<_> = profile
            .filters
            .into_iter()
            .enumerate()
            .filter(|(_, f)| f.enabled && !profile.bypass)
            .filter_map(|(index, f)| {
                let t = f.value / 100.;
                let op = if let Some(params) = f.adaptive {
                    Operation::Adaptive(f.value * 0.001 / std::f64::consts::LN_10, params)
                } else if let Some(plugin) = f.plugin {
                    Operation::Plugin(plugin, t)
                } else {
                    match f.kind.as_str() {
                        "smooth" => Operation::Smooth(t),
                        "KuuubeRaw" | "KuuubeSmooth" => {
                            let axes = if f.kind == "KuuubeRaw" {
                                [output.w / input.w, 0., 0., output.h / input.h]
                            } else {
                                let (sx, sy) =
                                    (f64::from(d.max_x) / d.width, f64::from(d.max_y) / d.height);
                                [cos * sx, sin * sx, -sin * sy, cos * sy]
                            };
                            Operation::DistanceWeight {
                                strength: f.value,
                                axes,
                            }
                        }
                        "smooth_ms" | "HawkuV1" => Operation::Timed(f.value * 0.001),
                        "Hawku" => Operation::Timed(f.value * 0.001 / -0.37f64.ln()),
                        "chatter" => Operation::Chatter(t),
                        "interpolate" => Operation::Interpolate(t),
                        "deadzone" => Operation::DeadzoneSquared(t * t),
                        _ => return None,
                    }
                };
                Some(Stage {
                    op,
                    scope: f.scope,
                    index,
                    last: (0., 0.),
                })
            })
            .collect();
        Self {
            d,
            max_pressure,
            input,
            output,
            display_rotation: (profile.display_rotation != 0.)
                .then(|| profile.display_rotation.to_radians().sin_cos()),
            sin: sin * ratio,
            sin_y: sin / ratio,
            edge: if profile.otd_geometry { 0. } else { 1. },
            cos,
            last: None,
            last_drag: false,
            timed: profile.mode == "relative" || !filters.is_empty(),
            filters,
            relative: (profile.mode == "relative")
                .then_some((profile.sensitivity_x, profile.sensitivity_y)),
            reset: Duration::from_millis(profile.reset_ms),
            clip: profile.clip,
            limit: profile.limit,
            threshold: profile.threshold,
            disable_pressure: profile.disable_pressure,
            curve: profile.curve,
        }
    }
    pub fn reset(&mut self) {
        // All enabled stages advance together. Clearing the shared timestamp
        // invalidates their history, including on an out-of-area report.
        self.last = None;
    }
    pub fn map(&mut self, pen: Pen, now: Instant) -> Option<Point> {
        self.map_inner::<false>(
            pen,
            [pen.x as f64, pen.y as f64],
            self.timed.then_some(now),
            None,
        )
    }
    pub fn map_live(&mut self, pen: Pen) -> Option<Point> {
        self.map_inner::<false>(
            pen,
            [pen.x as f64, pen.y as f64],
            self.timed.then(Instant::now),
            None,
        )
    }
    pub fn measured(&mut self, pen: Pen, trace: &mut Trace) -> Option<Point> {
        self.measured_at(pen, [pen.x as f64, pen.y as f64], trace)
    }
    pub fn plugin_pressure(&self, pressure: u32) -> (f64, bool) {
        let raw = pressure as f64 / self.max_pressure as f64;
        (
            self.curved_pressure(raw, raw),
            raw > 0. && raw * 100. >= self.threshold,
        )
    }
    fn curved_pressure(&self, raw: f64, adjusted: f64) -> f64 {
        let i = ((adjusted * 4.) as usize).min(3);
        if raw == 0. {
            0.
        } else if self.disable_pressure {
            1.
        } else {
            self.curve[i] + (self.curve[i + 1] - self.curve[i]) * (adjusted * 4. - i as f64)
        }
    }
    pub fn from_plugin(
        &mut self,
        pen: Pen,
        xy: [f64; 2],
        trace: Option<&mut Trace>,
    ) -> Option<Point> {
        if let Some(trace) = trace {
            self.measured_at(pen, xy, trace)
        } else {
            self.map_inner::<false>(pen, xy, self.timed.then(Instant::now), None)
        }
    }
    fn measured_at(&mut self, pen: Pen, xy: [f64; 2], trace: &mut Trace) -> Option<Point> {
        *trace = Trace::default();
        let Some(pt) = self.map_inner::<true>(pen, xy, self.timed.then(Instant::now), Some(trace))
        else {
            trace.rejection = Some(if pen.x > self.d.max_x || pen.y > self.d.max_y {
                Rejection::Position
            } else if pen.pressure > self.max_pressure {
                Rejection::Pressure
            } else {
                Rejection::Area
            });
            return None;
        };
        trace.contact = pt.contact;
        let r = self.output;
        if self.relative.is_none() {
            trace.screen = Some([pt.x - r.x, pt.y - r.y, r.w, r.h]);
        }
        Some(pt)
    }
    fn map_inner<const MEASURE: bool>(
        &mut self,
        pen: Pen,
        xy: [f64; 2],
        timestamp: Option<Instant>,
        mut trace: Option<&mut Trace>,
    ) -> Option<Point> {
        let d = self.d;
        if pen.x > d.max_x || pen.y > d.max_y || pen.pressure > self.max_pressure {
            self.reset();
            return None;
        }
        let a = self.input;
        let b = self.output;
        let dx = xy[0] * d.width / f64::from(d.max_x) - a.x - a.w / 2.;
        let dy = xy[1] * d.height / f64::from(d.max_y) - a.y - a.h / 2.;
        let (mut x, mut y) = (
            dx * self.cos - dy * self.sin,
            dx * self.sin_y + dy * self.cos,
        );
        // A stateless absolute mapping needs neither a clock nor history.
        let raw = pen.pressure as f64 / self.max_pressure as f64;
        let mut adjusted = raw;
        let drag = raw > 0. && raw * 100. >= self.threshold;
        if let Some(tr) = trace.as_deref_mut() {
            tr.raw = Some([dx + a.x + a.w / 2., dy + a.y + a.h / 2.]);
            tr.filtered = tr.raw;
        }
        if let Some(now) = timestamp {
            if self
                .last
                .is_some_and(|(t, _, _)| now.saturating_duration_since(t) > self.reset)
            {
                self.reset()
            }
            for stage in &mut self.filters {
                if (stage.scope == Scope::Drag && !drag) || (stage.scope == Scope::Hover && drag) {
                    continue;
                }
                let begin = MEASURE.then(Instant::now);
                let (u, v) = if self.last.is_some()
                    && (stage.scope == Scope::Both || drag == self.last_drag)
                {
                    stage.last
                } else {
                    (x, y)
                };
                match &stage.op {
                    Operation::Plugin(plugin, t) => {
                        let (dx, dy, p) = plugin.apply(x - u, y - v, adjusted, *t);
                        x = u + dx;
                        y = v + dy;
                        adjusted = p;
                    }
                    Operation::Adaptive(tau, [power, gain, offset, bias]) => {
                        if let Some((t, _, _)) = self.last {
                            let dt = now.saturating_duration_since(t).as_secs_f64();
                            let alpha = if *tau > 0. { -(-dt / tau).exp_m1() } else { 1. };
                            let len = ((x - u).powi(2) + (y - v).powi(2)).sqrt();
                            let attenuation = if *gain == 0. {
                                *bias
                            } else {
                                bias + gain / (len + offset).powf(*power)
                            };
                            let alpha = if attenuation > alpha {
                                alpha / attenuation
                            } else {
                                1.
                            };
                            x = u + (x - u) * alpha;
                            y = v + (y - v) * alpha;
                        }
                    }
                    Operation::DistanceWeight {
                        strength,
                        axes: [a, b, c, d],
                    } => {
                        // Kuuube response in display pixels or unrotated digitizer lines.
                        let (dx, dy) = (x - u, y - v);
                        let distance =
                            ((dx * a + dy * b).powi(2) + (dx * c + dy * d).powi(2)).sqrt();
                        let divisor = 30. + ((strength - distance - 1.7) / 1.96).powi(19);
                        if divisor > 0.9 {
                            let weight = 0.9 / divisor;
                            x = u + dx * weight;
                            y = v + dy * weight;
                        }
                    }
                    Operation::Timed(tau) => {
                        if *tau > 0.
                            && let Some((t, _, _)) = self.last
                        {
                            let retain =
                                (-now.saturating_duration_since(t).as_secs_f64() / tau).exp();
                            x += (u - x) * retain;
                            y += (v - y) * retain;
                        }
                    }
                    // Radial hysteresis in mm, retaining only the part of
                    // displacement outside the chosen noise radius.
                    Operation::Chatter(r) if *r > 0. => {
                        let (dx, dy) = (x - u, y - v);
                        let len2 = dx * dx + dy * dy;
                        if len2 <= r * r {
                            x = u;
                            y = v
                        } else {
                            let scale = r / len2.sqrt();
                            x -= dx * scale;
                            y -= dy * scale;
                        }
                    }
                    Operation::Chatter(_) => {}
                    Operation::Smooth(t) => {
                        x += (u - x) * t * 0.98;
                        y += (v - y) * t * 0.98;
                    }
                    Operation::Interpolate(t) => {
                        x += (u - x) * t * 0.5;
                        y += (v - y) * t * 0.5;
                    }
                    Operation::DeadzoneSquared(r) => {
                        if (u - x).powi(2) + (v - y).powi(2) < *r {
                            x = u;
                            y = v;
                        }
                    }
                }
                stage.last = (x, y);
                if let (Some(t), Some(tr)) = (begin, trace.as_deref_mut()) {
                    tr.stages[stage.index] = Some(t.elapsed().as_nanos() as u64);
                }
            }
            self.last_drag = drag;
            if let Some(tr) = trace {
                tr.filtered = Some([
                    x * self.cos + y * self.sin + a.x + a.w / 2.,
                    y * self.cos - x * self.sin_y + a.y + a.h / 2.,
                ]);
            }
            let prev = self.last.replace((now, x, y));
            if let Some((sx, sy)) = self.relative {
                let (_, u, v) = prev.unwrap_or((now, x, y));
                x = (x - u) * sx;
                y = (y - v) * sy;
            }
        }
        if self.relative.is_none() {
            let nx = x / a.w + 0.5;
            let ny = y / a.h + 0.5;
            if self.limit && (outside(nx, a.w, d.width) || outside(ny, a.h, d.height)) {
                self.reset();
                return None;
            }
            let map = |v: f64, size: f64| {
                if self.clip {
                    (v * size).clamp(0., (size - self.edge).max(0.))
                } else {
                    v * size
                }
            };
            x = b.x + map(nx, b.w);
            y = b.y + map(ny, b.h);
            if let Some((sin, cos)) = self.display_rotation {
                let (cx, cy) = (b.x + b.w * 0.5, b.y + b.h * 0.5);
                let (u, v) = (x - cx, y - cy);
                x = cx + u * cos - v * sin;
                y = cy + u * sin + v * cos;
            }
        }
        let pressure = self.curved_pressure(raw, adjusted);
        Some(Point {
            x,
            y,
            pressure,
            contact: drag,
        })
    }
}
// Include the mathematical edge even after cancellation in a tiny area.
// Bound the allowance in device space, well below a single sensor unit.
fn outside(n: f64, size: f64, span: f64) -> bool {
    let eps = 16. * f64::EPSILON * span / size;
    n < -eps || n > 1. + eps
}
#[cfg(test)]
mod tests {
    use super::*;
    fn make(mode: &str) -> Pipeline {
        Pipeline::new(
            Profile {
                mode: mode.into(),
                ..Default::default()
            },
            Digitizer {
                width: 100.,
                height: 50.,
                max_x: 1000,
                max_y: 500,
            },
            1024,
            &[Monitor {
                name: "m".into(),
                rect: Rect {
                    x: -1920.,
                    y: -50.,
                    w: 1920.,
                    h: 1080.,
                },
                primary: false,
            }],
        )
    }
    #[test]
    fn original_filter_fraction_survives_mapping() {
        let mut map = make("absolute");
        let p = Pen {
            x: 500,
            y: 250,
            ..Default::default()
        };
        let base = map.map_live(p).unwrap();
        let mut tr = Trace::default();
        let after = map
            .from_plugin(p, [500.25, 250.125], Some(&mut tr))
            .unwrap();
        assert!((after.x - base.x - 0.48).abs() < 1e-8);
        assert!((after.y - base.y - 0.27).abs() < 1e-8);
        assert_eq!(
            map.from_plugin(p, [500.25, 250.125], None).unwrap().x,
            after.x
        );
    }
    #[test]
    fn ranges() {
        let mut p = make("absolute");
        for x in 0..=1001 {
            let r = p.map(
                Pen {
                    x,
                    y: x / 2,
                    pressure: x,
                    ..Default::default()
                },
                Instant::now(),
            );
            if x > 1000 {
                assert!(r.is_none());
                continue;
            }
            let r = r.unwrap();
            assert!((-1920.0..=-1.0).contains(&r.x) && (-50.0..=1029.0).contains(&r.y));
            assert_eq!(r.pressure, x as f64 / 1024.);
        }
    }
    #[test]
    fn otd_centres_fractional_rotation_and_display_extension() {
        let c=crate::migration::import(r#"{"Profiles":[{"Tablet":"X","AbsoluteModeSettings":{"LockAspectRatio":true,"Tablet":{"X":71.25,"Y":47.5,"Width":60.5,"Height":45.5,"Rotation":23.5},"Display":{"X":-959.25,"Y":504.125,"Width":1920,"Height":1080}}}]}"#).unwrap();
        let mut p = c.profiles[0].clone();
        assert!(p.tablet_ratio && !p.lock_aspect);
        let d = Digitizer {
            width: 152.,
            height: 95.,
            max_x: 15200,
            max_y: 9500,
        };
        for display_rotation in [0., 90.] {
            p.display_rotation = display_rotation;
            let mut pipe = Pipeline::new(p.clone(), d, 2047, &[]);
            for x in (0..=15200).step_by(173) {
                for y in (0..=9500).step_by(137) {
                    let point = pipe
                        .map(
                            Pen {
                                x,
                                y,
                                ..Default::default()
                            },
                            Instant::now(),
                        )
                        .unwrap();
                    let (u, v) = (x as f64 / 100. - 71.25, y as f64 / 100. - 47.5);
                    let (s, c) = 23.5f64.to_radians().sin_cos();
                    let a = ((c * u + s * v) * 1920. / 60.5).clamp(-960., 960.);
                    let b = ((c * v - s * u) * 1080. / 45.5).clamp(-540., 540.);
                    let (a, b) = if display_rotation == 0. {
                        (a, b)
                    } else {
                        (-b, a)
                    };
                    assert!(
                        (point.x + 959.25 - a).abs() < 1e-8 && (point.y - 504.125 - b).abs() < 1e-8
                    );
                }
            }
        }
        p.mode = "relative".into();
        p.rotation = 90.;
        let mut pipe = Pipeline::new(p, Digitizer { max_y: 4750, ..d }, 2047, &[]);
        let now = Instant::now();
        pipe.map(Pen::default(), now).unwrap();
        let pt = pipe
            .map(
                Pen {
                    x: 100,
                    y: 50,
                    ..Default::default()
                },
                now,
            )
            .unwrap();
        assert!((pt.x - 5.).abs() < 1e-8 && (pt.y + 20.).abs() < 1e-8);
    }
    #[test]
    fn small_area_cardinal_edges() {
        let d = Digitizer {
            width: 152.,
            height: 95.,
            max_x: 15200,
            max_y: 9500,
        };
        let display = Rect {
            x: -3840.,
            y: -480.,
            w: 3840.,
            h: 2160.,
        };
        let tablet = Rect {
            x: 120.1,
            y: 64.3,
            w: 0.1,
            h: 0.1,
        };
        for rotation in [0., 90., 180., -90., 360.] {
            let mut pipe = Pipeline::new(
                Profile {
                    rotation,
                    display,
                    tablet,
                    limit: true,
                    ..Profile::osu()
                },
                d,
                2047,
                &[],
            );
            for i in 0..=10 {
                for j in 0..=10 {
                    let p = pipe
                        .map_live(Pen {
                            x: 12010 + i,
                            y: 6430 + j,
                            ..Pen::default()
                        })
                        .unwrap();
                    let (x, y) = match rotation {
                        90. => (j, 10 - i),
                        180. => (10 - i, 10 - j),
                        -90. => (10 - j, i),
                        _ => (i, j),
                    };
                    assert!((p.x - (-3840. + (x * 384).min(3839) as f64)).abs() < 1e-8);
                    assert!((p.y - (-480. + (y * 216).min(2159) as f64)).abs() < 1e-8);
                }
            }
            for (x, y) in [(12009, 6435), (12021, 6435), (12015, 6429), (12015, 6441)] {
                assert!(
                    pipe.map_live(Pen {
                        x,
                        y,
                        ..Pen::default()
                    })
                    .is_none()
                )
            }
        }
    }
    #[test]
    fn disabled_filters_and_competitive_mode_are_transparent() {
        let mut p = Profile::osu();
        p.filters.push(crate::config::Filter {
            scope: Default::default(),
            adaptive: None,
            kind: "smooth".into(),
            value: 100.,
            enabled: false,
            plugin: None,
        });
        let d = Digitizer {
            width: 152.,
            height: 95.,
            max_x: 15200,
            max_y: 9500,
        };
        let display = Monitor {
            name: "m".into(),
            primary: true,
            rect: Rect {
                x: -1920.,
                y: 100.,
                w: 2560.,
                h: 1440.,
            },
        };
        let mut a = Pipeline::new(p, d, 2047, std::slice::from_ref(&display));
        let mut b = Pipeline::new(Profile::default(), d, 2047, &[display]);
        for x in 0..=15200 {
            let pen = Pen {
                x,
                y: (x * 43) % 9501,
                pressure: x % 2048,
                ..Default::default()
            };
            let v = a.map_live(pen).unwrap();
            let w = b.map(pen, Instant::now()).unwrap();
            assert_eq!(
                (v.x, v.y, v.pressure, v.contact),
                (w.x, w.y, w.pressure, w.contact)
            );
        }
        assert!(a.filters.is_empty() && a.last.is_none());
    }
    #[test]
    fn filter_chain_drops_all_history_on_timeout_lift_and_bad_reports() {
        let d = Digitizer {
            width: 152.,
            height: 95.,
            max_x: 15200,
            max_y: 9500,
        };
        let mut p = Profile {
            display: Rect {
                x: 0.,
                y: 0.,
                w: 1920.,
                h: 1080.,
            },
            ..Profile::osu()
        };
        for kind in ["smooth", "deadzone", "interpolate"] {
            p.filters.push(crate::config::Filter {
                scope: Default::default(),
                adaptive: None,
                kind: kind.into(),
                value: 60.,
                enabled: true,
                plugin: None,
            })
        }
        let mut chain = Pipeline::new(p, d, 2047, &[]);
        let t = Instant::now();
        let a = Pen {
            x: 200,
            y: 300,
            ..Default::default()
        };
        let b = Pen {
            x: 13000,
            y: 8000,
            ..Default::default()
        };
        let expected = chain.map(b, t).unwrap().x;
        chain.map(a, t).unwrap();
        assert_ne!(
            chain.map(b, t + Duration::from_millis(100)).unwrap().x,
            expected
        );
        assert_eq!(
            chain.map(b, t + Duration::from_millis(201)).unwrap().x,
            expected
        );
        chain.map(a, t).unwrap();
        chain.reset();
        assert_eq!(chain.map(b, t).unwrap().x, expected);
        chain.map(a, t).unwrap();
        assert!(
            chain
                .map(
                    Pen {
                        pressure: 2048,
                        ..a
                    },
                    t
                )
                .is_none()
        );
        assert_eq!(chain.map(b, t).unwrap().x, expected);
    }
    #[test]
    fn rebase_on_display_move_and_restore() {
        let old = Rect {
            x: -1920.,
            y: 100.,
            w: 1920.,
            h: 1080.,
        };
        let now = Rect {
            x: 0.,
            y: 0.,
            w: 3840.,
            h: 2160.,
        };
        let r = Rect {
            x: -1680.,
            y: 100.,
            w: 1440.,
            h: 1080.,
        };
        let next = rebase(r, old, now);
        assert_eq!(
            next,
            Rect {
                x: 480.,
                y: 0.,
                w: 2880.,
                h: 2160.
            }
        );
        assert_eq!(r, rebase(next, now, old));
        let m = Monitor {
            name: "primary".into(),
            rect: now,
            primary: true,
        };
        assert_eq!(reference(&[m], "missing"), now);
    }
    #[test]
    fn scoped_filters_reset_and_measure_without_changing_motion() {
        let d = Digitizer {
            width: 100.,
            height: 100.,
            max_x: 10000,
            max_y: 10000,
        };
        let mut p = Profile {
            display: Rect {
                x: 0.,
                y: 0.,
                w: 1000.,
                h: 1000.,
            },
            ..Profile::osu()
        };
        for (kind, scope, value) in [
            ("chatter", Scope::Hover, 50.),
            ("smooth_ms", Scope::Drag, 10.),
        ] {
            p.filters.push(crate::config::Filter {
                kind: kind.into(),
                scope,
                value,
                enabled: true,
                adaptive: None,
                plugin: None,
            })
        }
        let mut pipe = Pipeline::new(p.clone(), d, 1024, &[]);
        let t = Instant::now();
        let mut trace = Trace::default();
        let mut sample = |x, pressure, ms, path: &mut Trace| {
            *path = Trace::default();
            pipe.map_inner::<true>(
                Pen {
                    x,
                    pressure,
                    ..Default::default()
                },
                [x as f64, 0.],
                Some(t + Duration::from_millis(ms)),
                Some(path),
            )
            .unwrap()
            .x
        };
        let a = sample(100, 0, 0, &mut trace);
        assert_eq!(a, sample(120, 0, 1, &mut trace));
        assert!(trace.stages[0].is_some() && trace.stages[1].is_none());
        assert!((sample(200, 1024, 2, &mut trace) - 20.).abs() < 1e-8);
        let b = sample(300, 1024, 12, &mut trace);
        assert!((b - (30. - 10. / std::f64::consts::E)).abs() < 1e-8);
        assert!(trace.stages[0].is_none() && trace.stages[1].is_some());
        assert!((sample(400, 0, 13, &mut trace) - 40.).abs() < 1e-8);
        p.bypass = true;
        let mut raw = Pipeline::new(p, d, 1024, &[]);
        assert!(!raw.timed);
        let pt = raw
            .measured(
                Pen {
                    x: 300,
                    ..Default::default()
                },
                &mut trace,
            )
            .unwrap();
        assert!((pt.x - 30.).abs() < 1e-8);
        assert_eq!(trace.raw, trace.filtered);
    }
    #[test]
    fn distance_filter_uses_digitizer_or_pixel_scale() {
        let d = Digitizer {
            width: 152.,
            height: 95.,
            max_x: 15200,
            max_y: 9500,
        };
        for kind in ["KuuubeSmooth", "KuuubeRaw", "Hawku", "HawkuV1"] {
            let mut p = Profile::osu();
            p.display = Rect {
                x: 0.,
                y: 0.,
                w: 1520.,
                h: 950.,
            };
            p.filters.push(crate::config::Filter {
                kind: kind.into(),
                value: 2.,
                scope: Scope::Both,
                enabled: true,
                adaptive: None,
                plugin: None,
            });
            let mut pipe = Pipeline::new(p, d, 2047, &[]);
            let now = Instant::now();
            let at = |x| Pen {
                x,
                y: 4500,
                ..Default::default()
            };
            let start = pipe.map(at(7600), now).unwrap();
            let next = pipe.map(at(7610), now + Duration::from_millis(2)).unwrap();
            let target = match kind {
                "KuuubeSmooth" => 1.,
                "KuuubeRaw" => 0.03,
                "Hawku" => 0.63,
                _ => 1. - (-1f64).exp(),
            };
            assert!((next.x - start.x - target).abs() < 1e-6);
            pipe.reset();
            assert!((pipe.map(at(7600), now).unwrap().x - start.x).abs() < 1e-8);
        }
    }
    #[test]
    fn lift() {
        let mut p = make("relative");
        let t = Instant::now();
        let x = |p: &mut Pipeline, x, t| {
            p.map(
                Pen {
                    x,
                    ..Default::default()
                },
                t,
            )
            .unwrap()
            .x
        };
        assert_eq!(x(&mut p, 100, t), 0.);
        assert_eq!(x(&mut p, 102, t).round(), 2.);
        assert_eq!(x(&mut p, 2, t + Duration::from_secs(1)), 0.);
        p.reset();
        assert_eq!(x(&mut p, 600, t), 0.);
    }
}

#[test]
fn virtual_desktop_and_filters() {
    use crate::config::Filter;
    let monitors = [
        Monitor {
            name: "A".into(),
            primary: true,
            rect: Rect {
                x: 0.,
                y: 0.,
                w: 1920.,
                h: 1080.,
            },
        },
        Monitor {
            name: "B".into(),
            primary: false,
            rect: Rect {
                x: -1280.,
                y: -50.,
                w: 1280.,
                h: 720.,
            },
        },
    ];
    let bounds = desktop(&monitors);
    assert_eq!(
        (bounds.x, bounds.y, bounds.w, bounds.h),
        (-1280., -50., 3200., 1130.)
    );
    let mut profile = Profile {
        monitor: "B".into(),
        rotation: 180.,
        ..Default::default()
    };
    let plugin = serde_json::from_str(include_str!("../../../examples/steady.json")).unwrap();
    profile.filters.push(Filter {
        scope: Default::default(),
        adaptive: None,
        kind: "@steady".into(),
        plugin: Some(plugin),
        value: 100.,
        enabled: true,
    });
    let mut pipeline = Pipeline::new(
        profile,
        Digitizer {
            width: 100.,
            height: 100.,
            max_x: 1000,
            max_y: 1000,
        },
        1024,
        &monitors,
    );
    let now = Instant::now();
    let first = pipeline
        .map(
            Pen {
                x: 500,
                y: 500,
                pressure: 512,
                ..Default::default()
            },
            now,
        )
        .unwrap();
    assert_eq!(first.x, -640.);
    assert!(first.pressure < 0.5);
    let second = pipeline
        .map(
            Pen {
                x: 1000,
                y: 500,
                ..Default::default()
            },
            now,
        )
        .unwrap();
    assert!((second.x + 1120.).abs() < 1e-6);
}
