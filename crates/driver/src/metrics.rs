//! Opt-in measurement. HID sends bounded, non-blocking samples after output.
//! The control thread owns the rolling window, aggregate statistics and JSON.
use crate::{
    Result,
    pipeline::{Rejection, Trace},
};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, VecDeque},
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, Receiver, SyncSender},
    },
    time::{Duration, Instant},
};
use tabbi_protocols::{Report, extended::ExtendedParser};
const WINDOW: usize = 512;
const QUEUE: usize = 4096;
// A diagnostic segmentation threshold only. No effect on filtering or mapping.
const PAUSE: Duration = Duration::from_millis(100);
const LEASE: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, PartialEq, Eq, Debug, Ord, PartialOrd, serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Hover,
    Drag,
    Out,
    Aux,
    OtherHid,
    Unparsed,
    PositionRange,
    PressureRange,
    OutsideArea,
}
impl Kind {
    fn accepted(self) -> bool {
        matches!(self, Self::Hover | Self::Drag)
    }
}
#[derive(Clone, Copy)]
struct Frame {
    at: Instant,
    index: u64,
    ns: u64,
    path: Trace,
    distance: Option<u8>,
    kind: Kind,
    id: Option<u8>,
    len: usize,
    native: Option<[u32; 3]>,
    pen: Option<tabbi_protocols::Pen>,
    // The Wacom driver can prepend a wrapper byte. Record the parser's
    // actual report ID and flags separately from the transport report ID.
    intuos: Option<[u8; 2]>,
}
impl Frame {
    fn interval(&self, prev: &Self) -> Option<Duration> {
        (prev.index.wrapping_add(1) == self.index)
            .then(|| self.at.saturating_duration_since(prev.at))
    }
    fn active_interval(&self, prev: &Self) -> Option<Duration> {
        self.interval(prev)
            .filter(|dt| self.kind.accepted() && prev.kind.accepted() && *dt < PAUSE)
    }
    fn filter_ns(&self) -> Option<u64> {
        self.path
            .stages
            .iter()
            .flatten()
            .copied()
            .reduce(u64::saturating_add)
    }
}
struct Producer {
    since: Instant,
    decoder: ExtendedParser,
    intuos_offset: Option<usize>,
    tx: SyncSender<Frame>,
}
struct Session {
    since: Instant,
    renewed: Instant,
    rx: Receiver<Frame>,
    window: VecDeque<Frame>,
    totals: Totals,
}
#[derive(Default)]
pub struct Probe {
    enabled: AtomicBool,
    missed: AtomicU64,
    // These locks are deliberately disjoint. Polls never take the writer lock.
    writer: Mutex<Option<Producer>>,
    data: Mutex<Option<Session>>,
}
impl Probe {
    pub fn active(&self) -> bool {
        self.enabled.load(Ordering::Acquire)
    }
    pub fn start(&self, parser: &str) -> Result<()> {
        let decoder = ExtendedParser::new(parser).ok_or("ReportParser")?;
        let intuos_offset = match parser.rsplit('.').next() {
            Some("IntuosReportParser") => Some(0),
            Some("WacomDriverIntuosReportParser") => Some(1),
            _ => None,
        };
        let (tx, rx) = mpsc::sync_channel(QUEUE);
        let window = VecDeque::with_capacity(WINDOW);
        let mut data = self.data.lock().map_err(|e| e.to_string())?;
        let mut writer = self.writer.lock().map_err(|e| e.to_string())?;
        let since = Instant::now();
        *writer = Some(Producer {
            since,
            decoder,
            intuos_offset,
            tx,
        });
        *data = Some(Session {
            since,
            renewed: since,
            rx,
            window,
            totals: Totals::default(),
        });
        self.missed.store(0, Ordering::Relaxed);
        self.enabled.store(true, Ordering::Release);
        Ok(())
    }
    fn close_writer(&self) {
        self.enabled.store(false, Ordering::Release);
        self.writer.lock().unwrap_or_else(|e| e.into_inner()).take();
    }
    pub fn stop(&self) {
        let mut data = self.data.lock().unwrap_or_else(|e| e.into_inner());
        self.close_writer();
        data.take();
    }
    pub fn expire(&self) {
        if self.active()
            && self
                .data
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .as_ref()
                .is_some_and(|s| s.renewed.elapsed() > LEASE)
        {
            self.stop()
        }
    }
    #[cold]
    pub fn push(
        &self,
        at: Instant,
        index: u64,
        ns: u64,
        path: Trace,
        bytes: &[u8],
        report: Option<Report>,
    ) {
        let Ok(mut guard) = self.writer.try_lock() else {
            self.missed.fetch_add(1, Ordering::Relaxed);
            return;
        };
        let Some(s) = guard.as_mut() else { return };
        if at < s.since {
            return;
        }
        let intuos: Option<[u8; 2]> = s
            .intuos_offset
            .and_then(|i| bytes.get(i..)?.first_chunk().copied());
        let (kind, native) = match report {
            Some(Report::Pen(p)) => {
                let kind = match path.rejection {
                    Some(Rejection::Position) => Kind::PositionRange,
                    Some(Rejection::Pressure) => Kind::PressureRange,
                    Some(Rejection::Area) => Kind::OutsideArea,
                    None if path.contact => Kind::Drag,
                    None => Kind::Hover,
                };
                (kind, Some([p.x, p.y, p.pressure]))
            }
            Some(Report::Out) => (Kind::Out, None),
            Some(Report::Aux { .. }) => (Kind::Aux, None),
            // The OTD Intuos parser returns a generic DeviceReport for these
            // headers. Do not infer motion or loss from them.
            None if intuos
                .is_some_and(|[id, flags]| id != 2 || (flags & 0x40 == 0 && flags != 0x80)) =>
            {
                (Kind::OtherHid, None)
            }
            None => (Kind::Unparsed, None),
        };
        let distance = s.decoder.distance(bytes).filter(|_| kind == Kind::Hover);
        let frame = Frame {
            at,
            index,
            ns,
            path,
            distance,
            kind,
            id: bytes.first().copied(),
            len: bytes.len(),
            native,
            pen: match report {
                Some(Report::Pen(p)) => Some(p),
                _ => None,
            },
            intuos,
        };
        if s.tx.try_send(frame).is_err() {
            self.missed.fetch_add(1, Ordering::Relaxed);
        }
    }
    pub fn snapshot(&self) -> Result<Value> {
        self.read(false)
    }
    pub fn finish(&self) -> Result<Value> {
        self.read(true)
    }
    fn read(&self, finish: bool) -> Result<Value> {
        let mut data = self.data.lock().map_err(|e| e.to_string())?;
        let s = data.as_mut().ok_or("Session ended")?;
        if finish {
            self.close_writer();
        }
        for frame in s.rx.try_iter().take(QUEUE) {
            s.totals.record(&frame, s.window.back());
            if s.window.len() == WINDOW {
                s.window.pop_front();
            }
            s.window.push_back(frame);
        }
        let now = Instant::now();
        s.renewed = now;
        let missed = self.missed.load(Ordering::Relaxed);
        let mut v = summary(s.window.make_contiguous(), missed, now);
        v["session"] = s.totals.json(now.saturating_duration_since(s.since), now);
        v["finished"] = json!(finish);
        if finish {
            data.take();
        }
        Ok(v)
    }
}

#[derive(Default, Clone, Copy)]
struct Running {
    n: u64,
    mean: f64,
    m2: f64,
    max: f64,
}
impl Running {
    fn add(&mut self, v: f64) {
        self.n += 1;
        let delta = v - self.mean;
        self.mean += delta / self.n as f64;
        self.m2 += delta * (v - self.mean);
        self.max = self.max.max(v);
    }
    fn json(&self) -> Value {
        if self.n == 0 {
            return Value::Null;
        }
        json!({"n":self.n,"mean":self.mean,"sd":(self.m2/self.n as f64).max(0.).sqrt(),"max":self.max})
    }
    fn rate(&self) -> Option<f64> {
        (self.mean > 0.).then_some(1000. / self.mean)
    }
}
#[derive(Default)]
struct Activity {
    count: u64,
    processing: Running,
    interval: Running,
}
impl Activity {
    fn add(&mut self, f: &Frame, dt: Option<Duration>) {
        self.count += 1;
        self.processing.add(f.ns as f64);
        if let Some(t) = dt {
            self.interval.add(ms(t))
        }
    }
    fn json(&self) -> Value {
        json!({"count":self.count,"interval_ms":self.interval.json(),"hz":self.interval.rate(),"processing_ns":self.processing.json()})
    }
}
#[derive(Default)]
struct Totals {
    recorded: u64,
    parsed: u64,
    kinds: BTreeMap<Kind, u64>,
    ids: BTreeMap<u8, u64>,
    pen: Activity,
    hover: Activity,
    drag: Activity,
    last_pen: Option<Instant>,
    all_processing: Running,
    breakdown: [Running; 4],
    hid_active: Running,
    bounds: Option<[[u32; 3]; 2]>,
    buttons: u32,
    aux: u64,
    tilt: bool,
    eraser: bool,
    duplicate: u64,
    discontinuities: u64,
    pauses: Running,
    filters: Running,
    stages: [Running; 12],
}
fn ms(t: Duration) -> f64 {
    t.as_secs_f64() * 1000.
}
impl Totals {
    fn record(&mut self, f: &Frame, prev: Option<&Frame>) {
        self.recorded += 1;
        self.parsed += u64::from(!matches!(f.kind, Kind::Unparsed | Kind::OtherHid));
        *self.kinds.entry(f.kind).or_default() += 1;
        if let Some(id) = f.id {
            *self.ids.entry(id).or_default() += 1
        }
        self.all_processing.add(f.ns as f64);
        if let Some(dt) = prev.and_then(|p| f.interval(p)) {
            if dt < PAUSE {
                self.hid_active.add(ms(dt))
            }
        } else if prev.is_some() {
            self.discontinuities += 1;
        }
        if f.kind.accepted() {
            if let Some(parts) = f.path.breakdown {
                for (sum, ns) in self.breakdown.iter_mut().zip(parts) {
                    sum.add(ns as f64);
                }
            }
            if let Some(p) = f.pen {
                self.buttons |= p.buttons;
                self.aux |= p.aux.unwrap_or_default();
                self.tilt |= p.tilt.is_some();
                self.eraser |= p.eraser;
                if prev.is_some_and(|last| last.pen == Some(p) && f.active_interval(last).is_some())
                {
                    self.duplicate += 1;
                }
                let a = [p.x, p.y, p.pressure];
                let [min, max] = self.bounds.get_or_insert([a, a]);
                for i in 0..3 {
                    min[i] = min[i].min(a[i]);
                    max[i] = max[i].max(a[i]);
                }
            }
        }
        if let Some(dt) = prev.and_then(|p| f.interval(p)).filter(|dt| *dt >= PAUSE) {
            self.pauses.add(ms(dt))
        }
        if f.kind.accepted() {
            self.last_pen = Some(f.at);
            let dt = prev.and_then(|p| f.active_interval(p));
            self.pen.add(f, dt);
            let part = if f.kind == Kind::Hover {
                &mut self.hover
            } else {
                &mut self.drag
            };
            part.add(f, dt.filter(|_| prev.is_some_and(|p| p.kind == f.kind)));
        }
        if let Some(n) = f.filter_ns() {
            self.filters.add(n as f64)
        }
        for (sum, time) in self.stages.iter_mut().zip(f.path.stages) {
            if let Some(ns) = time {
                sum.add(ns as f64)
            }
        }
    }
    fn json(&self, duration: Duration, now: Instant) -> Value {
        let rejected = [
            Kind::Unparsed,
            Kind::PositionRange,
            Kind::PressureRange,
            Kind::OutsideArea,
        ]
        .iter()
        .filter_map(|k| self.kinds.get(k))
        .sum::<u64>();
        json!({"duration_ms":ms(duration),"recorded":self.recorded,"parsed":self.parsed,
        "rejected":rejected,
        "latency_ns":{"parse":self.breakdown[0].json(),"mapping_with_filters":self.breakdown[1].json(),"otd":self.breakdown[2].json(),"output_and_bookkeeping":self.breakdown[3].json()},
        "active_hid_hz":self.hid_active.rate(),"active_hid_interval_ms":self.hid_active.json(),
        "integrity":{"discontinuities":self.discontinuities,"repeated_pen_state":self.duplicate},
        "tester":{"bounds":self.bounds,"buttons":self.buttons,"aux":self.aux.to_string(),"tilt":self.tilt,"eraser":self.eraser},
        "kinds":self.kinds,"report_ids":self.ids,"pen":self.pen.json(),"hover":self.hover.json(),"drag":self.drag.json(),
        "last_pen_age_ms":self.last_pen.map(|t|ms(now.saturating_duration_since(t))),
        "pauses_ms":self.pauses.json(),"all_processing_ns":self.all_processing.json(),
        "filter_ns":self.filters.json(),"stage_ns":self.stages.map(|s|s.json())})
    }
}
fn distribution(mut a: Vec<f64>) -> Value {
    if a.is_empty() {
        return Value::Null;
    }
    a.sort_unstable_by(f64::total_cmp);
    let n = a.len() as f64;
    let mean = a.iter().sum::<f64>() / n;
    let sd = (a.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n).sqrt();
    let p = |pct: usize| a[(a.len() * pct).div_ceil(100) - 1];
    json!({"n":a.len(),"mean":mean,"sd":sd,"p50":p(50),"p95":p(95),"p99":p(99),"max":a.last()})
}
fn summary(frames: &[Frame], missed: u64, now: Instant) -> Value {
    let intervals: Vec<_> = frames
        .windows(2)
        .filter_map(|w| w[1].active_interval(&w[0]).map(ms))
        .collect();
    let all_intervals = distribution(
        frames
            .windows(2)
            .filter_map(|w| w[1].interval(&w[0]).map(ms))
            .collect(),
    );
    let accepted = frames.iter().filter(|f| f.kind.accepted());
    let pen_count = accepted.clone().count();
    let stats = distribution(intervals.clone());
    let rate = |s: &Value| s["mean"].as_f64().filter(|v| *v > 0.).map(|v| 1000. / v);
    let hz = rate(&stats);
    let hid_hz = rate(&all_intervals);
    let median = stats["p50"].as_f64().unwrap_or_default();
    let gaps = if intervals.len() >= 8 && median > 0. {
        Some(intervals.iter().filter(|v| **v > median * 1.8).count())
    } else {
        None
    };
    let stages: Vec<_> = (0..12)
        .map(|i| {
            distribution(
                frames
                    .iter()
                    .filter_map(|s| s.path.stages[i].map(|n| n as f64))
                    .collect(),
            )
        })
        .collect();
    // Do not label a lift and a change of position as hardware jitter.
    let mut points = Vec::new();
    if let Some(last) = frames.last().filter(|f| f.kind.accepted()) {
        let mut next = last;
        for f in frames.iter().rev() {
            if f.kind != last.kind || (f.index != last.index && next.active_interval(f).is_none()) {
                break;
            }
            if let Some(pt) = f.path.raw {
                points.push(pt)
            }
            next = f;
        }
    }
    let noise = if points.len() >= 2 {
        let n = points.len() as f64;
        let x = points.iter().map(|p| p[0]).sum::<f64>() / n;
        let y = points.iter().map(|p| p[1]).sum::<f64>() / n;
        let dist = points
            .iter()
            .map(|p| (p[0] - x).powi(2) + (p[1] - y).powi(2));
        json!({"n":points.len(),"rms":(dist.clone().sum::<f64>()/n).sqrt(),"peak":dist.fold(0.,f64::max).sqrt()})
    } else {
        Value::Null
    };
    let time = distribution(accepted.map(|f| f.ns as f64).collect());
    let all_time = distribution(frames.iter().map(|f| f.ns as f64).collect());
    let filter_time = distribution(
        frames
            .iter()
            .filter_map(|f| f.filter_ns().map(|n| n as f64))
            .collect(),
    );
    let spikes = time["p50"].as_f64().filter(|_| pen_count >= 8).map(|m| {
        frames
            .iter()
            .filter(|f| f.kind.accepted() && f.ns as f64 > m * 3.)
            .count()
    });
    let samples: Vec<_> = frames
        .iter()
        .enumerate()
        .map(|(i, f)| {
            json!([
                f.at.duration_since(frames[0].at).as_micros(),
                f.index,
                f.ns,
                f.path.raw,
                f.path.filtered,
                f.distance,
                f.path.screen,
                f.kind,
                f.id,
                f.len,
                f.native,
                f.intuos,
                i.checked_sub(1)
                    .and_then(|j| f.active_interval(&frames[j]))
                    .map(ms)
            ])
        })
        .collect();
    json!({"schema":2,"version":env!("CARGO_PKG_VERSION"),"window_capacity":WINDOW,
    "pause_ms":PAUSE.as_millis(),"count":frames.len(),"pen_count":pen_count,"hz":hz,"hid_hz":hid_hz,
    "all_interval_ms":all_intervals,"all_processing_ns":all_time,"interval_ms":stats,"processing_ns":time,"long_intervals":gaps,"spikes":spikes,"monitor_missed":missed,"noise_mm":noise,
    "hover_units":distribution(frames.iter().filter_map(|f|f.distance.map(f64::from)).collect()),
    "filter_ns":filter_time,"stage_ns":stages,"columns":["elapsed_us","report","processing_ns","raw_mm","filtered_mm","distance_raw","mapped_xywh_px","kind","hid_id","length","native_x_y_pressure","intuos_id_flags","pen_interval_ms"],"age_ms":frames.last().map(|f| now.saturating_duration_since(f.at).as_millis()),"samples":samples})
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tester_tracks_physical_extent_and_breakdown() {
        let p = Probe::default();
        p.start("IntuosReportParser").unwrap();
        let start = Instant::now();
        for (i, x) in [5, 5, 20].into_iter().enumerate() {
            p.push(
                start + Duration::from_millis(i as u64 * 8),
                i as u64,
                100,
                Trace {
                    breakdown: Some([10, 60, 0, 30]),
                    ..Default::default()
                },
                &[2, 192],
                Some(Report::Pen(tabbi_protocols::Pen {
                    x,
                    y: 10,
                    pressure: x * 10,
                    buttons: 2,
                    ..Default::default()
                })),
            );
        }
        let v = p.finish().unwrap();
        let s = &v["session"];
        assert_eq!(s["active_hid_hz"], 125.);
        assert_eq!(s["tester"]["bounds"], json!([[5, 10, 50], [20, 10, 200]]));
        assert_eq!(s["integrity"]["repeated_pen_state"], 1);
        assert_eq!(s["latency_ns"]["mapping_with_filters"]["mean"], 60.);
    }
    #[test]
    fn bounded_actual_samples_and_gaps() {
        let probe = Probe::default();
        probe.start("IntuosReportParser").unwrap();
        let start = Instant::now();
        for i in 0..600 {
            let path = Trace {
                raw: Some([(i % 2) as f64, 1.]),
                ..Default::default()
            };
            probe.push(
                start + Duration::from_millis(i + if i >= 500 { 6 } else { 0 }),
                i,
                if i == 400 { 800 } else { 100 },
                path,
                &[2, 192, 1, 0, 1, 0, 0, 0, 13, 0],
                Some(Report::Pen(Default::default())),
            );
        }
        let v = probe.snapshot().unwrap();
        assert_eq!(v["count"], 512);
        assert_eq!(v["session"]["recorded"], 600);
        assert_eq!(v["session"]["pen"]["interval_ms"]["n"], 599);
        assert_eq!(v["long_intervals"], 1);
        assert_eq!(v["spikes"], 1);
        assert_eq!(v["noise_mm"]["rms"], 0.5);
        assert_eq!(v["processing_ns"]["p99"], 100.);
        assert_eq!(v["hover_units"]["p50"], 13.);
        probe.data.lock().unwrap().as_mut().unwrap().renewed -= Duration::from_secs(6);
        probe.expire();
        assert!(!probe.active());
        assert!(probe.snapshot().is_err());
    }

    #[test]
    fn intuos_session_keeps_lifts_and_range_failures_out_of_rates() {
        use crate::{
            catalog::Digitizer,
            config::{Profile, Rect},
            pipeline::Pipeline,
        };
        use tabbi_protocols::Parser;
        for (parser, offset) in [
            ("IntuosReportParser", 0),
            ("WacomDriverIntuosReportParser", 1),
        ] {
            let probe = Probe::default();
            probe.start(parser).unwrap();
            let start = Instant::now();
            let mut decoder = Parser::new(parser).unwrap();
            let mut profile = Profile {
                tablet: Rect {
                    x: 0.,
                    y: 0.,
                    w: 100.,
                    h: 70.,
                },
                limit: true,
                ..Profile::default()
            };
            profile.filters.push(
                serde_json::from_value(json!({"kind":"smooth","value":33,"enabled":true})).unwrap(),
            );
            let mut pipeline = Pipeline::new(
                profile,
                Digitizer {
                    width: 152.,
                    height: 95.,
                    max_x: 15200,
                    max_y: 9500,
                },
                1023,
                &[],
            );
            // A wrapped HID ID differs from the ID passed to the Intuos decoder.
            for (i, (t, flags, x, p)) in [
                (0, 192, 1u16, 0u16),
                (7, 192, 2, 0),
                (15, 192, 3, 200),
                (23, 192, 4, 300),
                (30, 128, 0, 0),
                (5080, 0, 0, 0),
                (5130, 192, 65535, 0),
                (5180, 192, 2, 2047),
                (5230, 192, 14000, 0),
                (5280, 192, 1, 0),
                (10330, 192, 2, 0),
            ]
            .into_iter()
            .enumerate()
            {
                let mut bytes = vec![42; offset];
                bytes.extend_from_slice(&[2, flags]);
                bytes.extend_from_slice(&x.to_le_bytes());
                bytes.extend_from_slice(&[15, 0]);
                bytes.extend_from_slice(&p.to_le_bytes());
                bytes.extend_from_slice(&[9, 0]);
                let report = decoder.parse(&bytes);
                let mut path = Trace::default();
                if let Some(Report::Pen(p)) = report {
                    pipeline.measured(p, &mut path);
                }
                probe.push(
                    start + Duration::from_millis(t),
                    i as u64,
                    100,
                    path,
                    &bytes,
                    report,
                );
                if i == 1 {
                    probe.snapshot().unwrap();
                }
            }
            let v = probe.finish().unwrap();
            assert!(!probe.active() && probe.snapshot().is_err());
            let s = &v["session"];
            assert_eq!(s["recorded"], 11);
            assert_eq!(s["parsed"], 10);
            assert_eq!(s["rejected"], 3);
            assert_eq!(
                s["kinds"],
                json!({"hover":4,"drag":2,"out":1,"other_hid":1,"position_range":1,"pressure_range":1,"outside_area":1})
            );
            assert_eq!(v["interval_ms"]["n"], 3);
            assert_eq!(v["interval_ms"]["max"], 8.);
            assert_eq!(s["hover"]["interval_ms"]["n"], 1);
            assert_eq!(s["drag"]["interval_ms"]["n"], 1);
            assert_eq!(s["pauses_ms"]["n"], 2);
            assert_eq!(s["stage_ns"][0]["n"], 7);
            assert_eq!(v["samples"][2][10], json!([3, 15, 200]));
            assert_eq!(v["samples"][2][11], json!([2, 192]));
            assert_eq!(v["samples"][2][8], if offset == 1 { 42 } else { 2 });
            assert!(v["samples"][2][3].is_array() && v["samples"][2][4].is_array());
            assert!(v["noise_mm"].is_null());
        }
    }
    #[test]
    fn non_pen_reports_never_look_like_a_slow_pen() {
        let probe = Probe::default();
        probe.start("IntuosReportParser").unwrap();
        let start = Instant::now();
        for i in 0..512 {
            probe.push(
                start + Duration::from_millis(50 * i),
                i,
                500,
                Trace::default(),
                &[3, 1, 0, 0],
                None,
            );
        }
        let v = probe.snapshot().unwrap();
        assert_eq!(v["hid_hz"], 20.);
        assert_eq!(v["all_processing_ns"]["p50"], 500.);
        assert_eq!(v["session"]["kinds"]["other_hid"], 512);
        for k in [
            "hz",
            "processing_ns",
            "interval_ms",
            "long_intervals",
            "noise_mm",
            "spikes",
        ] {
            assert!(v[k].is_null(), "{k}");
        }
        assert!(serde_json::to_vec(&v).unwrap().len() < 1024 * 1024);
    }
    #[test]
    fn snapshots_do_not_lock_the_producer_and_overflow_is_visible() {
        let probe = Probe::default();
        probe.start("IntuosReportParser").unwrap();
        let guard = probe.data.lock().unwrap();
        let at = Instant::now();
        for i in 0..QUEUE + 5 {
            probe.push(at, i as u64, 20, Trace::default(), &[2], None);
        }
        drop(guard);
        let v = probe.snapshot().unwrap();
        assert_eq!(v["monitor_missed"], 5);
        assert_eq!(v["session"]["kinds"]["unparsed"], QUEUE);
        assert_eq!(v["count"], WINDOW);
        probe.start("IntuosReportParser").unwrap();
        let v = probe.finish().unwrap();
        assert_eq!(v["session"]["recorded"], 0);
        assert_eq!(v["monitor_missed"], 0);
    }
    #[test]
    fn cumulative_filters_and_stats_survive_a_whole_idle_window() {
        let probe = Probe::default();
        probe.start("IntuosReportParser").unwrap();
        let start = Instant::now();
        for i in 0..4 {
            let mut trace = Trace {
                raw: Some([10., 11.]),
                ..Default::default()
            };
            trace.stages[0] = Some(35);
            probe.push(
                start + Duration::from_millis(i * 8),
                i,
                1340,
                trace,
                &[2, 192],
                Some(Report::Pen(Default::default())),
            );
        }
        for i in 4..530 {
            probe.push(
                start + Duration::from_millis(i * 50),
                i,
                200,
                Trace::default(),
                &[3, 0],
                Some(Report::Aux {
                    buttons: 0,
                    wheel: 0,
                }),
            );
        }
        let v = probe.finish().unwrap();
        assert_eq!(v["pen_count"], 0);
        assert!(v["hz"].is_null() && v["stage_ns"][0].is_null());
        assert_eq!(v["session"]["pen"]["hz"], 125.);
        assert_eq!(v["session"]["stage_ns"][0]["mean"], 35.);
        assert_eq!(v["session"]["kinds"]["aux"], 526);
    }
}
