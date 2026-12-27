//! Windows CPU benchmark. Compile the worker and output against an in-memory
//! HID source and INPUT sink. No HID handle or synthetic pointer is opened.
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
    hint::black_box,
    sync::atomic::{AtomicBool, Ordering},
    time::Instant,
};
pub use tabbi::{
    Result, bridge, catalog, config, data_dir, error, ipc, journal, metrics, migration, pipeline,
};
use tabbi::{
    config::{Filter, Profile, Rect},
    pipeline::{Monitor, Pipeline},
};
use tabbi_protocols::{Parser, Report};

struct Count;
thread_local! {static ALLOC:Cell<u64>=const{Cell::new(0)};}
#[global_allocator]
static COUNTER: Count = Count;
// SAFETY: all allocations and deallocations use the unchanged System layout.
// Only count requests, without allocating or panicking in the allocator.
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALLOC.update(|n| n + 1);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
const WIDTH: usize = 2048;
const BATCH: usize = 128;
const SAMPLES: usize = 8192;
thread_local! {
 static SOAK:Cell<Option<std::time::Duration>>=const{Cell::new(None)};
 static CASE:Cell<&'static str>=const{Cell::new("")};
 static WRITES:Cell<u64>=const{Cell::new(0)};
 static DIGEST:Cell<u64>=const{Cell::new(0)};
}
mod platform {
    pub use tabbi::platform::{conflicts, foreground, monitors, startup};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{INPUT, INPUT_MOUSE};
    pub fn send(v: INPUT) -> crate::Result<()> {
        let v = std::hint::black_box(v);
        assert_eq!(v.r#type, INPUT_MOUSE);
        // SAFETY: only the mouse arm of the tagged union is produced by these cases.
        let m = unsafe { v.Anonymous.mi };
        crate::WRITES.update(|n| n + 1);
        crate::DIGEST.update(|h| {
            h.rotate_left(5)
                .wrapping_add(((m.dx as u64) << 32) | m.dy as u64)
                ^ m.dwFlags as u64
        });
        Ok(())
    }
}
#[path = "../src/output.rs"]
pub mod output;

fn packets() -> Vec<[u8; 10]> {
    (0..WIDTH)
        .map(|i| {
            let a = i as f64 * std::f64::consts::TAU / WIDTH as f64;
            let x = (7600. + 2100. * (a * 3.).sin() + 2. * (a * 773.).cos()).round() as u16;
            let y = (4750. + 1450. * (a * 2.).cos() + 2. * (a * 499.).sin()).round() as u16;
            let mut p = [2, 192, 0, 0, 0, 0, 0, 0, 0, 0];
            p[2..4].copy_from_slice(&x.to_le_bytes());
            p[4..6].copy_from_slice(&y.to_le_bytes());
            p
        })
        .collect()
}
fn measure(name: &str, batch: usize, mut step: impl FnMut(usize)) {
    // A standalone measured probe has no GUI consumer. Fit each trial
    // inside its queue so we measure successful sends, never overflow.
    let probe = name.starts_with("worker-probe");
    for i in 0..if probe { 1024 } else { WIDTH * 8 } {
        step(i % WIDTH)
    }
    let count = if probe {
        3072 / batch
    } else if batch == 1 {
        131072
    } else {
        SAMPLES
    };
    let mut times = Vec::with_capacity(count);
    WRITES.set(0);
    DIGEST.set(0);
    let start = ALLOC.get();
    for n in 0..count {
        let t = Instant::now();
        for j in 0..batch {
            step((n * batch + j) % WIDTH);
        }
        times.push(t.elapsed().as_nanos() as f64 / batch as f64);
    }
    let allocations = ALLOC.get() - start;
    times.sort_unstable_by(f64::total_cmp);
    let avg = times.iter().sum::<f64>() / count as f64;
    let sd = (times.iter().map(|t| (t - avg).powi(2)).sum::<f64>() / count as f64).sqrt();
    let p = |i: usize| times[(i * count).div_ceil(1000) - 1];
    println!(
        "{name},{batch},{},{avg:.3},{:.3},{:.3},{:.3},{:.3},{sd:.3},{allocations},{},{:016x}",
        batch * count,
        p(500),
        p(950),
        p(990),
        p(999),
        WRITES.get(),
        DIGEST.get()
    );
    if name.starts_with("worker-") {
        assert_eq!(WRITES.get(), (batch * count) as u64);
        assert_eq!(allocations, 0);
    }
}
pub mod hid {
    use super::*;
    pub use tabbi::hid::{Found, Stop, detect, paths};
    pub fn run(
        _: &Found,
        _: &catalog::Model,
        _: bool,
        _: &Stop,
        mut receive: impl FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        let data = packets();
        let scenario = CASE.get();
        if let Some(duration) = SOAK.get() {
            let start = Instant::now();
            let mut reports = 0;
            let mut checksum = None;
            let before = ALLOC.get();
            loop {
                DIGEST.set(0);
                WRITES.set(0);
                for packet in &data {
                    receive(black_box(packet))?
                }
                assert_eq!(WRITES.get(), WIDTH as u64);
                assert_eq!(*checksum.get_or_insert(DIGEST.get()), DIGEST.get());
                reports += WIDTH;
                if start.elapsed() >= duration {
                    break;
                }
            }
            let allocations = ALLOC.get() - before;
            assert_eq!(allocations, 0);
            eprintln!(
                "soak {scenario} {duration:?} {reports} reports {allocations} allocations, checksums matched"
            );
            return Ok(());
        }
        let name = format!("worker-{scenario}");
        if scenario == "absolute" {
            measure(&name, 1, |i| receive(black_box(&data[i])).unwrap());
        }
        measure(&name, BATCH, |i| receive(black_box(&data[i])).unwrap());
        Ok(())
    }
}
// This target exercises only the worker. The daemon IPC and test helpers
// compiled from the same source are deliberately never called here.
#[allow(dead_code)]
mod driver {
    pub fn exercise(model: &Model, profile: Profile, displays: &[Monitor]) {
        assert_eq!(profile.mode, "absolute");
        let found = Found {
            path: String::new(),
            model: 0,
            id: model.digitizer_identifiers[0].clone(),
            aux: false,
            pen_path: None,
        };
        let stats = Stats::default();
        if crate::CASE.get().starts_with("probe") {
            stats.probe.start(&found.id.report_parser).unwrap();
        }
        process(
            &found,
            model,
            profile,
            displays,
            true,
            &stats,
            &hid::Stop::new().unwrap(),
        )
        .unwrap();
        assert_eq!(stats.rejected.load(Ordering::Relaxed), 0);
        if stats.probe.active() {
            let v = stats.probe.finish().unwrap();
            assert_eq!(v["monitor_missed"], 0);
            assert_eq!(v["session"]["pen"]["count"], 4096);
            assert_eq!(v["pen_count"], 512);
            assert!(
                v["samples"][0][3].is_array()
                    && v["samples"][0][4].is_array()
                    && v["samples"][0][6].is_array()
            );
        }
    }
    include!("../src/daemon.rs");
}
fn monitor() -> Monitor {
    Monitor {
        name: "main".into(),
        primary: true,
        rect: Rect {
            x: -1280.,
            y: 0.,
            w: 2560.,
            h: 1440.,
        },
    }
}
fn preset(name: &str) -> Profile {
    let mut p = Profile {
        tablet: Rect {
            x: 52.,
            y: 31.5,
            w: 48.,
            h: 32.,
        },
        ..Default::default()
    };
    p.competitive = name == "osu";
    let chain: &[&str] = match name {
        "smooth_ms" => &["smooth_ms"],
        "chatter" => &["chatter"],
        "smooth" => &["smooth"],
        "interpolate" => &["interpolate"],
        "deadzone" => &["deadzone"],
        "chain" => &["smooth", "deadzone", "interpolate"],
        "plugin" => &["@steady"],
        "rotated" => {
            p.rotation = 23.;
            &[]
        }
        "relative" => {
            p.mode = "relative".into();
            &[]
        }
        _ => &[],
    };
    p.filters = chain
        .iter()
        .map(|&kind| Filter {
            scope: Default::default(),
            adaptive: None,
            kind: kind.into(),
            value: 35.,
            enabled: true,
            plugin: kind.starts_with('@').then(|| {
                serde_json::from_str(include_str!("../../../examples/steady.json")).unwrap()
            }),
        })
        .collect();
    p
}
fn mapping(model: &catalog::Model) {
    let d = model.specifications.digitizer;
    let mut parser = Parser::new("IntuosReportParser").unwrap();
    let data = packets();
    let pens: Vec<_> = data
        .iter()
        .map(|buf| {
            let Some(Report::Pen(p)) = parser.parse(buf) else {
                panic!()
            };
            p
        })
        .collect();
    let mut reference = Vec::new();
    for name in [
        "absolute",
        "rotated",
        "relative",
        "smooth_ms",
        "chatter",
        "smooth",
        "interpolate",
        "deadzone",
        "chain",
        "plugin",
    ] {
        let mut pipeline = Pipeline::new(preset(name), d, 2047, &[monitor()]);
        measure(&format!("map-{name}"), BATCH, |i| {
            let p = black_box(pens[i]);
            black_box(pipeline.map_live(p)).unwrap();
        });
        if matches!(name, "rotated" | "relative") {
            continue;
        }
        pipeline.reset();
        let start = Instant::now();
        let mut points = vec![];
        for i in 0..WIDTH * 2 {
            let p = pipeline
                .map(
                    pens[i % WIDTH],
                    start + std::time::Duration::from_millis(i as u64),
                )
                .unwrap();
            if i >= WIDTH {
                points.push([p.x, p.y])
            }
        }
        if reference.is_empty() {
            reference = points.clone()
        }
        let mut err = 0.;
        let mut accel = 0.;
        for i in 0..WIDTH {
            for axis in 0..2 {
                err += (points[i][axis] - reference[i][axis]).powi(2);
                accel += (points[(i + 1) % WIDTH][axis] + points[(i + WIDTH - 1) % WIDTH][axis]
                    - 2. * points[i][axis])
                    .powi(2);
            }
        }
        eprintln!(
            "motion,{name},{:.6},{:.6}",
            (err / WIDTH as f64).sqrt(),
            (accel / WIDTH as f64).sqrt()
        );
    }
}
fn event_cost() {
    use windows_sys::Win32::{
        Foundation::CloseHandle,
        System::Threading::{CreateEventW, ResetEvent},
    };
    // SAFETY: private event, no I/O, closed after the last operation.
    unsafe {
        let h = CreateEventW(std::ptr::null(), 1, 0, std::ptr::null());
        assert!(!h.is_null());
        measure("ResetEvent", BATCH, |_| assert_ne!(ResetEvent(h), 0));
        CloseHandle(h);
    }
}
// All events terminate at the in-memory sink above. Compare a position-only
// packet with one carrying every button, tip pressure and wheel activity.
fn check_motion_only() {
    let point = pipeline::Point {
        x: 123.,
        y: 100.,
        pressure: 1.,
        contact: true,
    };
    let mut samples = Vec::new();
    for pen in [
        tabbi_protocols::Pen::default(),
        tabbi_protocols::Pen {
            pressure: 2047,
            buttons: u32::MAX,
            aux: Some(u64::MAX),
            wheel: 1,
            ..Default::default()
        },
    ] {
        DIGEST.set(0);
        WRITES.set(0);
        let mut output = output::Output::new(
            &Profile {
                tip: String::new(),
                buttons: vec![],
                wheel: false,
                ..Profile::osu()
            },
            monitor().rect,
            false,
        )
        .unwrap();
        output.pen(pen, point).unwrap();
        output.aux(u64::MAX, -1).unwrap();
        output.out().unwrap();
        drop(output);
        assert_eq!(WRITES.get(), 1);
        samples.push(DIGEST.get());
    }
    assert_eq!(samples[0], samples[1]);
    eprintln!("Unbound motion-only sink passed");
}
fn main() {
    if !std::env::args().any(|a| a == "--bench") {
        return;
    }
    check_motion_only();
    let threads = std::env::var("TABBI_BENCH_LOAD")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or_default()
        .min(12);
    let stop = AtomicBool::new(false);
    let model = catalog::catalog()
        .into_iter()
        .find(|m| m.name == "Wacom CTL-472")
        .unwrap();
    if std::env::var_os("TABBI_LOG_BENCH").is_some() {
        use journal::{Journal, Level};
        let root = std::env::temp_dir().join(format!("tabbi-bench-log-{}", std::process::id()));
        println!("case,batch,packets,mean,p50,p95,p99,p999,sd,allocations,outputs,checksum");
        for round in 0..5 {
            let mut cases = ["off", "log", "probe", "probe-log"];
            cases.rotate_left(round % 4);
            for name in cases {
                CASE.set(name);
                std::thread::scope(|s| {
                    if name.ends_with("log") {
                        let mut log = Journal::new(&root);
                        let stop = &stop;
                        s.spawn(move || {
                            while !stop.load(Ordering::Relaxed) {
                                log.push(Level::Debug, "Simulated controller event");
                                std::thread::sleep(std::time::Duration::from_millis(1));
                            }
                        });
                    }
                    driver::exercise(&model, preset("osu"), &[monitor()]);
                    stop.store(true, Ordering::Relaxed);
                });
                stop.store(false, Ordering::Relaxed);
            }
        }
        let _ = std::fs::remove_file(root.join("Tabbi.log"));
        let _ = std::fs::remove_dir(root);
        return;
    }
    if let Some(sec) = std::env::var("TABBI_SOAK_SECONDS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|s| *s > 0)
    {
        SOAK.set(Some(std::time::Duration::from_secs(sec.min(86400))));
        CASE.set("osu");
        driver::exercise(&model, preset("osu"), &[monitor()]);
        return;
    }
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                let mut n = 1u64;
                while !stop.load(Ordering::Relaxed) {
                    n = black_box(n.wrapping_mul(3).rotate_left(7))
                }
            });
        }
        struct Stop<'a>(&'a AtomicBool);
        impl Drop for Stop<'_> {
            fn drop(&mut self) {
                self.0.store(true, Ordering::Relaxed)
            }
        }
        let _finish = Stop(&stop);
        println!("case,batch,packets,mean,p50,p95,p99,p999,sd,allocations,outputs,checksum");
        if threads == 0 {
            event_cost();
        }
        mapping(&model);
        for name in ["absolute", "osu", "rotated", "chain", "plugin"] {
            CASE.set(name);
            driver::exercise(&model, preset(name), &[monitor()]);
        }
    });
}
