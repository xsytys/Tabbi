use crate::{
    Result,
    catalog::{self, Model},
    config::{Config, Profile},
    hid::{self, Found},
    ipc,
    journal::{Journal, Level},
    output::Output,
    pipeline::{Monitor, Pipeline, desktop},
    platform,
};
use serde_json::{Value, json};
use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
use tabbi_protocols::{Parser, Pen, Report};
#[derive(Default)]
struct Sample {
    active: bool,
    error: String,
    reported: bool,
}
// Single writer. Odd sequence marks a publication in progress. Acquire
// loads of individual fields also order any newer writer's opening marker
// before the final version check. No non-atomic payload or unsafe reads.
#[derive(Default)]
struct Preview {
    sequence: AtomicU64,
    xy: AtomicU64,
    pressure_buttons: AtomicU64,
    tilt: AtomicU64,
    has_tilt: AtomicBool,
    aux: AtomicU64,
}
impl Preview {
    fn publish(&self, n: u64, p: Pen, aux: u64) {
        let version = n.wrapping_mul(2);
        let pack = |x: u32, y: u32| u64::from(x) | (u64::from(y) << 32);
        self.sequence.store(version | 1, Ordering::Release);
        self.xy.store(pack(p.x, p.y), Ordering::Release);
        self.pressure_buttons
            .store(pack(p.pressure, p.buttons), Ordering::Release);
        if let Some((x, y)) = p.tilt {
            self.tilt.store(pack(x as u32, y as u32), Ordering::Release);
        }
        self.has_tilt.store(p.tilt.is_some(), Ordering::Release);
        self.aux.store(aux, Ordering::Release);
        self.sequence.store(version, Ordering::Release);
    }
    fn read(&self) -> (Pen, u64) {
        loop {
            let v = self.sequence.load(Ordering::Acquire);
            if v & 1 != 0 {
                std::thread::yield_now();
                continue;
            }
            let xy = self.xy.load(Ordering::Acquire);
            let pb = self.pressure_buttons.load(Ordering::Acquire);
            let tilt = self.tilt.load(Ordering::Acquire);
            let has = self.has_tilt.load(Ordering::Acquire);
            let aux = self.aux.load(Ordering::Acquire);
            if self.sequence.load(Ordering::Acquire) == v {
                return (
                    Pen {
                        x: xy as u32,
                        y: (xy >> 32) as u32,
                        pressure: pb as u32,
                        buttons: (pb >> 32) as u32,
                        tilt: has.then_some((tilt as i32, (tilt >> 32) as i32)),
                        ..Default::default()
                    },
                    aux,
                );
            }
        }
    }
}
struct Capture {
    since: Instant,
    until: Instant,
    frames: Vec<(u64, [u8; 128], usize)>,
}
impl Capture {
    fn new(seconds: u64) -> Self {
        let frames = Vec::with_capacity(512);
        let since = Instant::now();
        Self {
            since,
            until: since + Duration::from_secs(seconds),
            frames,
        }
    }
}
#[derive(Default)]
struct Stats {
    preview: Preview,
    probe: crate::metrics::Probe,
    packets: AtomicU64,
    rejected: AtomicU64,
    sample: Mutex<Sample>,
    recording: AtomicBool,
    capture: Mutex<Option<Capture>>,
    dropped: AtomicU64,
}
impl Stats {
    #[cold]
    fn record(&self, buf: &[u8], at: Instant) {
        if let Ok(mut guard) = self.capture.try_lock() {
            let Some(c) = guard.as_mut() else { return };
            // Use HID arrival time even when the GUI is delayed or has exited.
            if at < c.since {
                return;
            }
            if at >= c.until {
                self.recording.store(false, Ordering::Release);
                return;
            }
            if buf.len() <= 128 && c.frames.len() < 512 {
                let micros = at.duration_since(c.since).as_micros() as u64;
                let mut bytes = [0; 128];
                bytes[..buf.len()].copy_from_slice(buf);
                c.frames.push((micros, bytes, buf.len()));
                return;
            }
        }
        self.dropped.fetch_add(1, Ordering::Relaxed);
    }
}
struct Worker {
    found: Found,
    profile: Profile,
    enabled: bool,
    can_retry: bool,
    stats: Arc<Stats>,
    stop: Arc<hid::Stop>,
    thread: Option<thread::JoinHandle<()>>,
    discard_capture_at: Option<Instant>,
    last: u64,
    hz: f64,
}
impl Worker {
    fn finished(&self) -> bool {
        self.thread
            .as_ref()
            .is_none_or(thread::JoinHandle::is_finished)
    }
    fn matches(&self, found: &Found, profile: &Profile, enabled: bool) -> bool {
        self.enabled == enabled && self.found == *found && self.profile == *profile
    }
    fn start(
        found: Found,
        model: Model,
        profile: Profile,
        monitors: Vec<Monitor>,
        enabled: bool,
        can_retry: bool,
    ) -> Result<Self> {
        let stop = Arc::new(hid::Stop::new()?);
        let signal = stop.clone();
        let stats = Arc::<Stats>::default();
        let f = found.clone();
        let p = profile.clone();
        let s = stats.clone();
        let thread = thread::Builder::new()
            .spawn(move || {
                let result = process(&f, &model, p, &monitors, enabled, &s, &signal);
                let mut v = s.sample.lock().unwrap_or_else(|e| e.into_inner());
                v.active = false;
                if let Err(e) = result {
                    v.error = e
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            enabled,
            can_retry,
            stop,
            found,
            profile,
            stats,
            thread: Some(thread),
            discard_capture_at: None,
            last: 0,
            hz: 0.,
        })
    }
    fn stop(&mut self) {
        self.stop.request();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
    fn status(&self, m: &Model) -> Value {
        let v = self.stats.sample.lock().unwrap_or_else(|e| e.into_inner());
        let (active, error) = (v.active, v.error.clone());
        drop(v);
        let (p, aux) = self.stats.preview.read();
        let s = &m.specifications;
        let d = s.digitizer;
        let (tx, ty) = p.tilt.unwrap_or_default();
        json!({"name":m.name,"profile":self.profile.name,"width":d.width,"height":d.height,"max_x":d.max_x,"max_y":d.max_y,"max_pressure":s.pen.max_pressure,
 "pen_buttons":s.pen.button_count,"aux_buttons":s.auxiliary_buttons.as_ref().map_or(0,|a|a.button_count),"parser":self.found.id.report_parser,
 "active":active,"error":error,"packets":self.stats.packets.load(Ordering::Relaxed),"rejected":self.stats.rejected.load(Ordering::Relaxed),"hz":self.hz.round(),
 "x":p.x as f64/d.max_x as f64,"y":p.y as f64/d.max_y as f64,"pressure":p.pressure as f64/s.pen.max_pressure as f64,
 "has_tilt":p.tilt.is_some(),"tilt_x":tx,"tilt_y":ty,"buttons":p.buttons,"aux":aux})
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.stop()
    }
}
fn process(
    found: &Found,
    model: &Model,
    profile: Profile,
    monitors: &[Monitor],
    enabled: bool,
    stats: &Stats,
    stop: &hid::Stop,
) -> Result<()> {
    if enabled && !found.aux && profile.has_extensions() {
        worker::<true>(found, model, profile, monitors, enabled, stats, stop)
    } else {
        worker::<false>(found, model, profile, monitors, enabled, stats, stop)
    }
}
// Specialize once per reader. Native profiles have no per-report host branch.
fn worker<const HOST: bool>(
    found: &Found,
    model: &Model,
    profile: Profile,
    monitors: &[Monitor],
    enabled: bool,
    stats: &Stats,
    stop: &hid::Stop,
) -> Result<()> {
    let mut parser = Parser::new(&found.id.report_parser).ok_or("ReportParser")?;
    let spec = &model.specifications;
    let d = spec.digitizer;
    let mut bridge = if HOST {
        let map = Pipeline::new(profile.clone(), d, spec.pen.max_pressure, monitors);
        Some(crate::bridge::Bridge::start(&profile, model, &map)?)
    } else {
        None
    };
    let mut out = if enabled && !(HOST && bridge.as_ref().is_some_and(|b| b.output())) {
        Some(Output::new(&profile, desktop(monitors), found.aux)?)
    } else {
        None
    };
    let competitive = profile.competitive && enabled;
    let skip_tilt = profile.disable_tilt;
    let mut map = Pipeline::new(profile, d, spec.pen.max_pressure, monitors);
    let mut trace = crate::pipeline::Trace::default();
    let mut count = 0u64;
    let mut pen = Pen::default();
    let mut aux = 0;
    stats.sample.lock().map_err(|e| e.to_string())?.active = true;
    hid::run(found, model, enabled, stop, |buf| {
        let probe = stats.probe.active();
        let recording = stats.recording.load(Ordering::Acquire);
        let arrival = (probe || recording).then(Instant::now);
        // hid::run has already checked the exact input length against HIDP_CAPS.
        let report = parser.parse(buf);
        let parsed = if probe {
            arrival.unwrap().elapsed().as_nanos() as u64
        } else {
            0
        };
        let mut mapped = 0;
        let mut hosted = 0;
        let mut publish = true;
        match report {
            Some(Report::Pen(mut p)) if !found.aux => {
                let point = if HOST && let Some(b) = bridge.as_mut().filter(|b| b.pre()) {
                    let start = Instant::now();
                    let Some((x, y, updated)) = b.step(1, p.x as f64, p.y as f64, p, buf)? else {
                        return Ok(());
                    };
                    if x < 0.
                        || y < 0.
                        || x > d.max_x as f64
                        || y > d.max_y as f64
                        || updated.pressure > spec.pen.max_pressure
                    {
                        return Err("OTD response range".into());
                    }
                    p = updated;
                    hosted = start.elapsed().as_nanos() as u64;
                    map.from_plugin(p, [x, y], probe.then_some(&mut trace))
                } else if probe {
                    map.measured(p, &mut trace)
                } else {
                    map.map_live(p)
                };
                if probe {
                    mapped = (arrival.unwrap().elapsed().as_nanos() as u64)
                        .saturating_sub(parsed + hosted)
                }
                if let Some(mut point) = point {
                    if HOST && let Some(b) = bridge.as_mut().filter(|b| b.post()) {
                        let start = Instant::now();
                        let Some((x, y, updated)) = b.step(2, point.x, point.y, p, buf)? else {
                            return Ok(());
                        };
                        if updated.pressure > spec.pen.max_pressure {
                            return Err("OTD pressure range".into());
                        }
                        if updated.pressure != p.pressure {
                            (point.pressure, point.contact) = map.plugin_pressure(updated.pressure);
                        }
                        p = updated;
                        point.x = x;
                        point.y = y;
                        hosted += start.elapsed().as_nanos() as u64;
                        if probe && let Some(s) = &mut trace.screen {
                            s[0] = x;
                            s[1] = y
                        }
                    }
                    // Only the optional UI preview is sampled. Never coalesce output,
                    // recording, key transitions, lift or calibration data.
                    publish = !competitive
                        || count & 7 == 0
                        || p.buttons != pen.buttons
                        || p.aux != pen.aux
                        || (p.pressure == 0) != (pen.pressure == 0)
                        || p.eraser != pen.eraser;
                    pen = p;
                    if let Some(keys) = p.aux {
                        aux = keys
                    }
                    if let Some(o) = &mut out {
                        o.pen(
                            if skip_tilt {
                                Pen { tilt: None, ..p }
                            } else {
                                p
                            },
                            point,
                        )?
                    }
                } else {
                    stats.rejected.fetch_add(1, Ordering::Relaxed);
                    pen = Pen::default();
                    if let Some(o) = &mut out {
                        o.out()?
                    }
                }
            }
            Some(Report::Aux { buttons, wheel }) => {
                aux = buttons;
                if let Some(o) = &mut out {
                    o.aux(buttons, wheel)?
                }
            }
            Some(Report::Out) => {
                pen = Pen::default();
                if HOST && let Some(b) = bridge.as_mut() {
                    b.step(3, 0., 0., Pen::default(), buf)?;
                }
                map.reset();
                if let Some(o) = &mut out {
                    o.out()?
                }
            }
            _ => {
                stats.rejected.fetch_add(1, Ordering::Relaxed);
            }
        }
        // One writer per collection. Do not serialize the input thread with an
        // atomic read-modify-write or a GUI/recording lock before output.
        count = count.wrapping_add(1);
        stats.packets.store(count, Ordering::Relaxed);
        if let Some(now) = arrival {
            if probe {
                let elapsed = now.elapsed().as_nanos() as u64;
                let path = if matches!(report, Some(Report::Pen(_))) && !found.aux {
                    trace
                } else {
                    Default::default()
                };
                let mut path = path;
                path.breakdown = Some([
                    parsed,
                    mapped,
                    hosted,
                    elapsed.saturating_sub(parsed + mapped + hosted),
                ]);
                stats.probe.push(now, count, elapsed, path, buf, report);
            }
            if recording {
                stats.record(buf, now);
            }
        }
        if publish {
            stats.preview.publish(count, pen, aux)
        }
        Ok(())
    })
}
struct Daemon {
    dir: PathBuf,
    config: Config,
    revision: u64,
    models: Vec<Model>,
    paths: Vec<String>,
    found: Vec<Found>,
    focus: Instant,
    workers: Vec<Worker>,
    monitors: Vec<Monitor>,
    logs: Journal,
    exe: String,
    startup: bool,
    suspended: Option<Instant>,
    settle: bool,
    scan: Instant,
    tick: Instant,
    quit: bool,
    safe: bool,
}
impl Daemon {
    fn log(&mut self, msg: String) {
        self.event(Level::Error, &msg)
    }
    fn event(&mut self, level: Level, msg: &str) {
        if level <= self.config.log_level {
            self.logs.push(level, msg)
        }
    }
    fn new() -> Result<Self> {
        let dir = crate::data_dir();
        let (mut config, load_error) = match Config::load(&dir) {
            Ok(c) => (c, None),
            Err(e) => (Config::default(), Some(e)),
        };
        let safe = std::env::args().any(|v| v == "--safe-mode") || dir.join("safe-mode").is_file();
        if safe {
            config.safe();
        }
        let (models, catalog_note) = catalog::updates::load(&dir);
        let mut s = Self {
            dir: dir.clone(),
            config,
            // Fits in a JavaScript safe integer. Reject stale GUI requests even
            // after a daemon restart with offline edits.
            revision: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|e| e.to_string())?
                .as_micros() as u64,
            models,
            paths: vec![],
            found: vec![],
            focus: Instant::now(),
            workers: vec![],
            monitors: vec![],
            logs: Journal::new(&dir),
            exe: String::new(),
            startup: platform::startup(None)?,
            suspended: None,
            settle: false,
            scan: Instant::now(),
            tick: Instant::now(),
            quit: false,
            safe: false,
        };
        if safe {
            s.safe = true;
            s.event(Level::Error, "Safe Mode");
        }
        if let Some(msg) = catalog_note {
            s.log(msg)
        }
        if let Some(e) = load_error {
            s.log(format!("settings.json: {e}"))
        }
        if let Ok(files) = std::fs::read_dir(s.dir.join("devices")) {
            for file in files.flatten().take(100) {
                if file.path().extension().is_none_or(|x| x != "json")
                    || file.metadata().map_or(true, |m| m.len() > 131072)
                {
                    continue;
                }
                match std::fs::read_to_string(file.path())
                    .map_err(|e| e.to_string())
                    .and_then(|v| catalog::custom(&v))
                {
                    Ok(m) => s.models.push(m),
                    Err(e) => s.log(format!("{}: {e}", file.path().display())),
                }
            }
        }
        s.refresh(true)?;
        Ok(s)
    }
    fn suspend(&mut self) {
        self.event(Level::Info, "Suspend");
        self.suspended = Some(Instant::now());
        for w in &self.workers {
            w.stop.request()
        }
        self.workers.clear();
        self.settle = true;
    }
    fn refresh(&mut self, force: bool) -> Result<()> {
        if self.suspended.is_some() {
            return Ok(());
        }
        let paths = hid::paths()?;
        let monitors = platform::monitors();
        let geometry_changed = self.monitors != monitors;
        let retry = self.workers.iter().any(|w| w.can_retry && w.finished());
        if !force && !self.settle && self.paths == paths && !geometry_changed && !retry {
            return Ok(());
        }
        if force || self.paths != paths || retry || self.settle {
            // A present path can precede usable indexed strings after wake.
            self.settle = force || self.paths != paths || retry;
            self.found = hid::detect(&paths, &self.models);
            self.paths = paths;
        }
        self.monitors = monitors;
        Self::anchor(&mut self.config, &self.monitors);
        if self.config.auto_profile || self.config.lock_game {
            self.exe = platform::foreground();
        }
        self.reconcile(force || geometry_changed)?;
        self.event(
            Level::Info,
            &format!("HID: {} · Tabbi: {}", self.paths.len(), self.workers.len()),
        );
        Ok(())
    }
    fn reconcile(&mut self, force: bool) -> Result<()> {
        if self.suspended.is_some() {
            return Ok(());
        }
        let enabled = self.config.enabled;
        if self.monitors.is_empty() && enabled {
            for w in &self.workers {
                w.stop.request()
            }
            self.workers.clear();
            return Err("EnumDisplayMonitors".into());
        }
        // Keep the HID handles, held buttons and filter history of unaffected
        // readers. Stop all obsolete readers before reopening any collection.
        let mut old = std::mem::take(&mut self.workers);
        let mut plan = Vec::new();
        for f in &self.found {
            let model = &self.models[f.model];
            let Some(p) = self.config.select(&model.name, &self.exe) else {
                continue;
            };
            let existing = old.iter().position(|w| !force && w.matches(f, p, enabled));
            let (keep, can_retry) = match existing {
                Some(i) if old[i].can_retry && !p.has_extensions() && old[i].finished() => {
                    (None, false)
                }
                Some(i) => (Some(old.swap_remove(i)), false),
                None => (None, true),
            };
            plan.push((f, model, p, keep, can_retry));
        }
        for w in &old {
            w.stop.request()
        }
        drop(old);
        let mut failure = None;
        for (f, model, p, keep, retry) in plan {
            if let Some(w) = keep {
                self.workers.push(w);
            } else {
                match Worker::start(
                    f.clone(),
                    model.clone(),
                    p.clone(),
                    self.monitors.clone(),
                    enabled,
                    retry,
                ) {
                    Ok(w) => self.workers.push(w),
                    Err(e) => failure = Some(e),
                }
            }
        }
        failure.map_or(Ok(()), Err)
    }
    fn tick(&mut self) {
        let resumed = self.scan.elapsed() > Duration::from_secs(10);
        if let Some(since) = self.suspended {
            if since.elapsed() < Duration::from_secs(10) {
                return;
            }
            self.suspended = None;
        }
        if self.scan.elapsed() >= Duration::from_secs(2) {
            self.scan = Instant::now();
            if let Err(e) = self.refresh(resumed) {
                self.log(e)
            }
        }
        if (self.config.lock_game || self.config.auto_profile && !self.found.is_empty())
            && self.focus.elapsed() >= Duration::from_millis(100)
        {
            self.focus = Instant::now();
            let exe = platform::foreground();
            if exe != self.exe {
                self.exe = exe;
                if self.config.auto_profile
                    && let Err(e) = self.reconcile(false)
                {
                    self.log(e)
                }
            }
        }
        let sec = self.tick.elapsed().as_secs_f64();
        if sec >= 1. {
            for w in &mut self.workers {
                w.stats.probe.expire();
                if w.discard_capture_at
                    .is_some_and(|until| Instant::now() >= until)
                {
                    w.stats.recording.store(false, Ordering::Release);
                    w.stats
                        .capture
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .take();
                    w.discard_capture_at = None;
                }
                if w.finished() && self.config.log_level >= Level::Error {
                    let mut sample = w.stats.sample.lock().unwrap_or_else(|e| e.into_inner());
                    if !sample.reported && !sample.error.is_empty() {
                        self.logs.push(Level::Error, &sample.error);
                        sample.reported = true;
                    }
                }
                let n = w.stats.packets.load(Ordering::Relaxed);
                // Allow another automatic reconnect after a successful retry.
                // Persistent open/init failures never loop writes to a device.
                if n != w.last && !w.finished() {
                    w.can_retry = true;
                }
                w.hz = (n - w.last) as f64 / sec;
                w.last = n
            }
            self.tick = Instant::now()
        }
    }
    fn status(&self, include_config: bool) -> Value {
        let mut devices = vec![];
        for w in self.workers.iter().filter(|w| !w.found.aux) {
            let mut d = w.status(&self.models[w.found.model]);
            if let Some(a) = self
                .workers
                .iter()
                .find(|a| a.found.aux && a.found.pen_path.as_deref() == Some(w.found.path.as_str()))
            {
                // An auxiliary interface contributes only its buttons and error.
                d["aux"] = json!(a.stats.preview.aux.load(Ordering::Acquire));
                let sample = a.stats.sample.lock().unwrap_or_else(|e| e.into_inner());
                if !sample.error.is_empty() {
                    d["error"] = Value::String(sample.error.clone());
                }
            }
            devices.push(d);
        }
        let mut data = json!({"safe":self.safe,"version":env!("CARGO_PKG_VERSION"),"revision":self.revision,"running":true,"locked":self.locked(),"hotkeys":self.config.hotkeys,"startup":self.startup,"monitors":self.monitors,"hid_count":self.paths.len(),"models":self.models.len(),"logs":self.logs.recent,"log_dropped":self.logs.count()});
        data["devices"] = Value::Array(devices);
        if include_config {
            data["config"] = json!(self.config);
        }
        data
    }
    fn anchor(c: &mut Config, monitors: &[Monitor]) {
        if monitors.is_empty() {
            return;
        }
        for p in &mut c.profiles {
            if p.display.w > 0. && p.anchor.w == 0. {
                p.anchor = crate::pipeline::reference(monitors, &p.monitor)
            }
        }
    }
    fn save(&mut self, mut c: Config) -> Result<()> {
        Self::anchor(&mut c, &self.monitors);
        if self.config.enabled && !c.enabled {
            c.validate()?;
            for w in &self.workers {
                w.stop.request()
            }
        }
        // Even a full disk or read-only portable folder must not leave
        // output active after an explicit pause.
        if let Err(e) = c.save(&self.dir) {
            if self.config.enabled && !c.enabled && c.validate().is_ok() {
                self.config.enabled = false;
                self.revision += 1;
                self.reconcile(false)?;
            }
            return Err(e);
        }
        if c.enabled {
            self.safe = false;
        }
        let restart = c.enabled != self.config.enabled
            || c.active != self.config.active
            || c.profiles != self.config.profiles
            || c.lock_game != self.config.lock_game
            || c.auto_profile != self.config.auto_profile;
        self.config = c;
        self.event(Level::Debug, "Settings saved");
        self.revision += 1;
        if restart {
            self.exe = if self.config.auto_profile || self.config.lock_game {
                platform::foreground()
            } else {
                String::new()
            };
            self.reconcile(false)?
        }
        Ok(())
    }
    fn locked(&self) -> bool {
        self.config.lock_game && self.exe.eq_ignore_ascii_case("osu!.exe")
    }
    fn handle(&mut self, q: Value) -> Result<Value> {
        let cmd = q["cmd"].as_str().ok_or("cmd")?;
        if self.config.lock_game
            && matches!(
                cmd,
                "save"
                    | "profile"
                    | "import"
                    | "startup"
                    | "enable"
                    | "add-device"
                    | "detect"
                    | "restore"
                    | "previous"
            )
            && !(cmd == "enable" && q["enabled"] == false)
            && platform::foreground().eq_ignore_ascii_case("osu!.exe")
        {
            return Err("Game locked".into());
        }
        if matches!(cmd, "save" | "previous" | "restore" | "import")
            && q["revision"].as_u64() != Some(self.revision)
        {
            return Err("Revision conflict".into());
        }
        match cmd {
            "safe-mode" => {
                let mut c = self.config.clone();
                c.safe();
                self.save(c)?;
                self.safe = true;
            }
            "previous" => {
                self.save(Config::previous(&self.dir)?)?;
                self.safe = false;
            }
            "suspend" => {
                self.suspend();
                return Ok(json!(true));
            }
            "refresh" => {
                if q["resume"] == true {
                    self.suspended = None;
                    self.settle = true;
                }
                self.refresh(q["resume"] == true)?;
                return Ok(json!(true));
            }
            "preview-import" => {
                let (config, skipped) =
                    crate::migration::preview(q["text"].as_str().ok_or("text")?)?;
                return Ok(
                    json!({"count":config.profiles.len(),"skipped":skipped,"revision":self.revision}),
                );
            }
            "validate-profile" => {
                let mut p: Profile =
                    serde_json::from_value(q["profile"].clone()).map_err(|e| e.to_string())?;
                p.extensions.clear();
                p.app.clear();
                p.device.clear();
                Config {
                    profiles: vec![p.clone()],
                    active: p.name.clone(),
                    ..Config::default()
                }
                .validate()?;
                return Ok(json!(p));
            }
            "history" => return Ok(json!(Config::history(&self.dir))),
            "restore" => self.save(Config::restore(
                &self.dir,
                q["id"].as_u64().ok_or("history")?,
            )?)?,
            "conflicts" => return Ok(json!(platform::conflicts()?)),
            "analyze" => {
                let action = q["action"].as_str().ok_or("action")?;
                if matches!(action, "stop" | "start") {
                    for w in &self.workers {
                        w.stats.probe.stop();
                    }
                    if action == "stop" {
                        return Ok(json!(true));
                    }
                }
                let w = self
                    .workers
                    .iter()
                    .filter(|w| !w.found.aux)
                    .nth(q["device"].as_u64().unwrap_or_default() as usize)
                    .ok_or("HID")?;
                if w.finished() {
                    return Err("HID".into());
                }
                match action {
                    "start" => w.stats.probe.start(&w.found.id.report_parser)?,
                    "poll" | "finish" => {}
                    _ => return Err("action".into()),
                }
                let mut v = if action == "finish" {
                    w.stats.probe.finish()?
                } else {
                    w.stats.probe.snapshot()?
                };
                let id = &w.found.id;
                let spec = &self.models[w.found.model].specifications;
                v["parser"] = json!(id.report_parser);
                v["device"] = json!({"vid":id.vid,"pid":id.pid,"input_length":id.input_report_length,"max_x":spec.digitizer.max_x,"max_y":spec.digitizer.max_y,"max_pressure":spec.pen.max_pressure,"width_mm":spec.digitizer.width,"height_mm":spec.digitizer.height});
                v["mode"] = json!(w.profile.mode);
                v["bypass"] = json!(w.profile.bypass);
                v["threshold_percent"] = json!(w.profile.threshold);
                v["name"] = json!(self.models[w.found.model].name);
                v["profile"] = json!(w.profile.name);
                v["filters"] = json!(w.profile.filters);
                v["output"] = json!(w.enabled);
                return Ok(v);
            }
            "status" => {}
            "detect" => self.refresh(true)?,
            "save" => {
                self.save(serde_json::from_value(q["config"].clone()).map_err(|e| e.to_string())?)?
            }
            "profile" => {
                let mut c = self.config.clone();
                c.active = if let Some(index) = q["index"].as_u64() {
                    c.profiles
                        .get(index as usize)
                        .ok_or("profile")?
                        .name
                        .clone()
                } else {
                    q["name"].as_str().ok_or("name")?.into()
                };
                self.save(c)?
            }
            "enable" => {
                let mut c = self.config.clone();
                c.enabled = q["enabled"].as_bool().ok_or("enabled")?;
                self.save(c)?
            }
            "startup" => {
                self.startup = platform::startup(Some(q["enabled"].as_bool().ok_or("enabled")?))?
            }
            "import" => {
                let mut imported = crate::migration::import(q["text"].as_str().ok_or("text")?)?;
                imported.updates = self.config.updates.clone();
                self.save(imported)?
            }
            "export" => {
                let mut public = self.config.clone();
                for p in &mut public.profiles {
                    p.extensions.clear();
                }
                return Ok(Value::String(
                    serde_json::to_string_pretty(&public).map_err(|e| e.to_string())?,
                ));
            }
            "add-device" => {
                if self.config.enabled {
                    return Err("Pause output first".into());
                }
                let text = q["text"].as_str().ok_or("JSON")?;
                let model = catalog::custom(text)?;
                if self
                    .models
                    .iter()
                    .any(|m| m.name.eq_ignore_ascii_case(&model.name))
                {
                    return Err("Duplicate model".into());
                }
                let folder = self.dir.join("devices");
                std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
                let index = (0..100)
                    .find(|i| !folder.join(format!("custom-{i}.json")).exists())
                    .ok_or("100 devices")?;
                let path = folder.join(format!("custom-{index}.json"));
                use std::io::Write;
                let mut file = std::fs::File::create_new(path).map_err(|e| e.to_string())?;
                file.write_all(text.as_bytes())
                    .and_then(|_| file.sync_all())
                    .map_err(|e| e.to_string())?;
                self.event(Level::Info, &format!("HID + {}", model.name));
                self.models.push(model);
                self.refresh(true)?;
            }
            "diagnostics" => {
                let mut v = self.status(false);
                redact_diagnostics(&mut v);
                return Ok(Value::String(
                    serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?,
                ));
            }
            "record" | "capture" => {
                let w = self
                    .workers
                    .iter_mut()
                    .filter(|w| !w.found.aux)
                    .nth(q["device"].as_u64().unwrap_or_default() as usize)
                    .ok_or("HID")?;
                let name = &self.models[w.found.model].name;
                if q["model"].as_str().is_some_and(|model| model != name) {
                    return Err("HID".into());
                }
                w.discard_capture_at = None;
                let stats = &w.stats;
                stats.recording.store(false, Ordering::Release);
                let mut slot = stats.capture.lock().map_err(|e| e.to_string())?;
                if cmd == "record" {
                    let seconds = q["seconds"].as_u64().unwrap_or(30).clamp(1, 30);
                    let capture = Capture::new(seconds);
                    // Give delayed clients time to retrieve a completed trace.
                    w.discard_capture_at = Some(capture.until + Duration::from_secs(30));
                    *slot = Some(capture);
                    stats.dropped.store(0, Ordering::Relaxed);
                    drop(slot);
                    stats.recording.store(true, Ordering::Release);
                    return Ok(
                        json!({"device":q["device"].as_u64().unwrap_or_default(),"model":name}),
                    );
                }
                let capture = slot.take().ok_or("Capture expired")?;
                drop(slot);
                let data: Vec<_> = capture
                    .frames
                    .iter()
                    .map(|(t, b, n)| json!([t, &b[..*n]]))
                    .collect();
                return Ok(
                    json!({"version":env!("CARGO_PKG_VERSION"),"model":name,"profile":w.profile.name,"parser":w.found.id.report_parser,"vid":w.found.id.vid,"pid":w.found.id.pid,"count":data.len(),"capacity":512,"max_bytes":128,"dropped":stats.dropped.load(Ordering::Relaxed),"frames":data}),
                );
            }
            "quit" => {
                self.quit = true;
                return Ok(json!(true));
            }
            _ => return Err("Unknown command".into()),
        }
        Ok(self.status(cmd != "status" || q["revision"].as_u64() != Some(self.revision)))
    }
}
fn redact_diagnostics(v: &mut Value) {
    if let Some(obj) = v.as_object_mut() {
        obj.remove("logs");
        obj.remove("locked");
        if let Some(items) = obj.get_mut("devices").and_then(Value::as_array_mut) {
            for item in items.iter_mut().filter_map(Value::as_object_mut) {
                item.retain(|key, _| {
                    matches!(
                        key.as_str(),
                        "parser"
                            | "active"
                            | "packets"
                            | "rejected"
                            | "hz"
                            | "max_x"
                            | "max_y"
                            | "max_pressure"
                            | "pen_buttons"
                            | "aux_buttons"
                    )
                });
            }
        }
        if let Some(monitors) = obj.get_mut("monitors").and_then(Value::as_array_mut) {
            for monitor in monitors.iter_mut().filter_map(Value::as_object_mut) {
                monitor.remove("name");
            }
        }
    }
}
#[test]
fn diagnostics_do_not_export_pen_or_identity() {
    let mut v = json!({"logs":["PRIVATE"],"monitors":[{"name":"PRIVATE","w":80}],"devices":[{"x":0.2,"aux":1,"pressure":0.3,"profile":"PRIVATE","name":"PRIVATE","error":"PRIVATE","packets":1}]});
    redact_diagnostics(&mut v);
    assert_eq!(v, json!({"monitors":[{"w":80}],"devices":[{"packets":1}]}));
}
pub fn run() -> Result<()> {
    let mut pipe = ipc::Pipe::server()?;
    let mut s = Daemon::new()?;
    while !s.quit {
        s.tick();
        if let Err(e) = pipe.serve(|q| s.handle(q)) {
            s.log(e)
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn offline() -> Daemon {
        let model = catalog::catalog()
            .into_iter()
            .find(|m| m.name == "Wacom CTL-472")
            .unwrap();
        let found = Found {
            path: "offline".into(),
            model: 0,
            id: model.digitizer_identifiers[0].clone(),
            aux: false,
            pen_path: None,
        };
        let now = Instant::now();
        Daemon {
            dir: PathBuf::new(),
            config: Config::default(),
            revision: 1234567890123456,
            models: vec![model],
            paths: vec![],
            found: vec![found],
            workers: vec![],
            monitors: vec![],
            logs: Journal::new(&std::env::temp_dir().join("tabbi-offline")),
            exe: String::new(),
            startup: false,
            suspended: None,
            settle: false,
            scan: now,
            focus: now,
            tick: now,
            quit: false,
            safe: false,
        }
    }
    fn offline_worker(d: &Daemon, stats: Arc<Stats>) -> Worker {
        Worker {
            found: d.found[0].clone(),
            profile: d.config.profiles[0].clone(),
            enabled: false,
            can_retry: false,
            stats,
            stop: Arc::new(hid::Stop::new().unwrap()),
            thread: None,
            discard_capture_at: None,
            last: 42,
            hz: 123.,
        }
    }
    #[test]
    fn status_combines_pen_and_auxiliary_worker() {
        let mut d = offline();
        d.workers.push(offline_worker(&d, Arc::default()));
        let mut aux = offline_worker(&d, Arc::default());
        aux.found.aux = true;
        aux.found.pen_path = Some(d.found[0].path.clone());
        aux.stats.preview.publish(1, Pen::default(), 42);
        aux.stats.sample.lock().unwrap().error = "aux disconnected".into();
        d.workers.push(aux);
        let status = d.status(false);
        let list = status["devices"].as_array().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0]["aux"], 42);
        assert_eq!(list[0]["error"], "aux disconnected");
        assert_eq!(list[0]["profile"], "Desktop");
        if std::env::var_os("TABBI_STATUS_BENCH").is_some() {
            let start = Instant::now();
            for _ in 0..50_000 {
                std::hint::black_box(d.status(false));
            }
            println!(
                "status_ns={} bytes={}",
                start.elapsed().as_nanos() / 50_000,
                status.to_string().len()
            );
        }
    }
    #[test]
    fn poll_requires_same_revision_and_conflicts_do_not_write() {
        let mut d = offline();
        let full = d.handle(json!({"cmd":"status"})).unwrap();
        assert_eq!(full["config"]["active"], "Desktop");
        let same = json!({"cmd":"status","revision":d.revision});
        assert!(d.handle(same.clone()).unwrap().get("config").is_none());
        d.revision += 1;
        assert_eq!(d.handle(same).unwrap()["config"], full["config"]);
        for cmd in ["save", "restore", "previous", "import"] {
            for revision in [Value::Null, full["revision"].clone()] {
                assert_eq!(
                    d.handle(json!({"cmd":cmd,"revision":revision}))
                        .unwrap_err(),
                    "Revision conflict"
                );
            }
        }
    }
    #[test]
    fn preserve_reader_on_unrelated_changes_and_retire_on_disconnect() {
        let mut d = offline();
        let stats = Arc::new(Stats::default());
        let worker = offline_worker(&d, stats.clone());
        assert!(worker.finished());
        assert!(!worker.matches(&d.found[0], &worker.profile, true));
        assert!(!worker.matches(&d.found[0], &Profile::osu(), false));
        d.workers.push(worker);
        let rec = d
            .handle(json!({"cmd":"record","device":0,"seconds":2}))
            .unwrap();
        assert_eq!(rec["model"], "Wacom CTL-472");
        let since = stats.capture.lock().unwrap().as_ref().unwrap().since;
        stats.record(&[2, 192], since + Duration::from_micros(10));
        assert!(
            d.handle(json!({"cmd":"capture","device":0,"model":"other"}))
                .is_err()
        );
        let trace = d
            .handle(json!({"cmd":"capture","device":0,"model":"Wacom CTL-472"}))
            .unwrap();
        assert_eq!(trace["count"], 1);
        assert_eq!(trace["frames"][0][0], 10);
        assert_eq!(trace["frames"][0][1], json!([2, 192]));
        assert!(!stats.recording.load(Ordering::Acquire));
        d.config.profiles[1].rotation = 90.;
        d.paths.push("unrelated".into());
        d.reconcile(false).unwrap();
        assert_eq!(d.workers.len(), 1);
        assert!(Arc::ptr_eq(&d.workers[0].stats, &stats));
        assert_eq!(d.workers[0].last, 42);
        d.found.clear();
        d.reconcile(false).unwrap();
        assert!(d.workers.is_empty());
    }
    #[test]
    fn concurrent_snapshots_keep_fields_together() {
        let preview = Preview::default();
        let done = AtomicBool::new(false);
        thread::scope(|s| {
            s.spawn(|| {
                for i in 1..=200000u32 {
                    preview.publish(
                        i as u64,
                        Pen {
                            x: i,
                            y: i * 2,
                            pressure: i,
                            buttons: i,
                            tilt: Some((i as i32, -(i as i32))),
                            ..Default::default()
                        },
                        i as u64,
                    );
                }
                done.store(true, Ordering::Release)
            });
            while !done.load(Ordering::Acquire) {
                let (p, aux) = preview.read();
                assert_eq!(
                    (p.x, p.y, p.pressure, p.buttons),
                    (aux as u32, 2 * aux as u32, aux as u32, aux as u32)
                );
                if aux > 0 {
                    assert_eq!(p.tilt, Some((aux as i32, -(aux as i32))))
                }
            }
        });
        assert_eq!(preview.read().1, 200000)
    }
    #[test]
    fn simulated_suspend_and_resume_retain_paused_configuration() {
        let mut d = offline();
        d.found.clear();
        let before = d.config.clone();
        assert_eq!(d.handle(json!({"cmd":"suspend"})).unwrap(), true);
        d.tick();
        assert!(d.suspended.is_some() && d.workers.is_empty());
        d.handle(json!({"cmd":"refresh","resume":true})).unwrap();
        assert_eq!(d.config, before);
        assert!(d.suspended.is_none() && d.settle);
    }
    #[test]
    fn capture_respects_request_boundaries_without_a_client() {
        let stats = Stats::default();
        let capture = Capture::new(2);
        let (start, end) = (capture.since, capture.until);
        *stats.capture.lock().unwrap() = Some(capture);
        stats.recording.store(true, Ordering::Release);
        stats.record(&[1], start - Duration::from_micros(1));
        stats.record(&[2], end - Duration::from_micros(1));
        stats.record(&[3], end);
        assert!(!stats.recording.load(Ordering::Acquire));
        let c = stats.capture.lock().unwrap().take().unwrap();
        assert_eq!(c.frames.len(), 1);
        assert_eq!(c.frames[0].0, 1_999_999);
        assert_eq!(c.frames[0].1[0], 2);
        assert_eq!(stats.dropped.load(Ordering::Relaxed), 0);
    }
    #[test]
    fn bounded_recording_never_waits_for_a_consumer() {
        let stats = Stats::default();
        let c = Capture::new(2);
        let t = c.since;
        *stats.capture.lock().unwrap() = Some(c);
        stats.recording.store(true, Ordering::Release);
        let lock = stats.capture.lock().unwrap();
        stats.record(&[0; 10], t);
        drop(lock);
        for n in 1..=513 {
            stats.record(&[1; 10], t + Duration::from_micros(n));
        }
        stats.record(&[0; 129], t + Duration::from_micros(514));
        assert_eq!(
            stats.capture.lock().unwrap().as_ref().unwrap().frames.len(),
            512
        );
        assert_eq!(stats.dropped.load(Ordering::Relaxed), 3);
    }
}
