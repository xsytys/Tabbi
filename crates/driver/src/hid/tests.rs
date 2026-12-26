//! Exercise the actual overlapped path on local bytes, never on a tablet.
use super::*;
use std::{io::Write, time::Duration};
use windows_sys::Win32::System::Pipes::*;

fn pair() -> (Handle, std::fs::File) {
    let path = format!(
        r"\\.\pipe\Tabbi-transfer-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    );
    // SAFETY: local-only single-use pipe. The writer opens before the first read.
    let server = Handle::new(unsafe {
        CreateNamedPipeW(
            wide(&path).as_ptr(),
            PIPE_ACCESS_INBOUND | FILE_FLAG_OVERLAPPED | FILE_FLAG_FIRST_PIPE_INSTANCE,
            PIPE_TYPE_BYTE | PIPE_REJECT_REMOTE_CLIENTS,
            1,
            0,
            65536,
            500,
            null(),
        )
    })
    .unwrap();
    let client = std::fs::OpenOptions::new().write(true).open(path).unwrap();
    (server, client)
}

#[test]
fn ready_and_pending() {
    let (h, mut client) = pair();
    let ev = Handle::event().unwrap();
    let stop = Stop::new().unwrap();
    let mut frame = [0; 10];
    client.write_all(&[1; 10]).unwrap();
    assert_eq!(transfer(&h, &ev, &mut frame, false, &stop).unwrap(), 10);
    assert_eq!(frame, [1; 10]);
    let tx = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(5));
        client.write_all(&[2; 10]).unwrap()
    });
    assert_eq!(transfer(&h, &ev, &mut frame, false, &stop).unwrap(), 10);
    assert_eq!(frame, [2; 10]);
    tx.join().unwrap();
    assert!(transfer(&h, &ev, &mut frame, false, &stop).is_err());
}
#[test]
fn stop_waiting() {
    let (h, _client) = pair();
    let ev = Handle::event().unwrap();
    let stop = Stop::new().unwrap();
    std::thread::scope(|s| {
        s.spawn(|| {
            std::thread::sleep(Duration::from_millis(10));
            stop.request()
        });
        let t = std::time::Instant::now();
        assert_eq!(transfer(&h, &ev, &mut [0; 10], false, &stop).unwrap(), 0);
        eprintln!(
            "stop incl. sleep: {:.2} ms",
            t.elapsed().as_secs_f64() * 1000.
        );
    });
}
#[test]
#[ignore = "Run in release with one test thread for timing"]
fn ready_cost() {
    let (h, mut client) = pair();
    let ev = Handle::event().unwrap();
    let stop = Stop::new().unwrap();
    let mut samples = Vec::with_capacity(4096);
    let mut frame = [0; 10];
    for _ in 0..4096 {
        client.write_all(&[1; 1280]).unwrap();
        let t = std::time::Instant::now();
        for _ in 0..128 {
            assert_eq!(transfer(&h, &ev, &mut frame, false, &stop).unwrap(), 10);
        }
        samples.push(t.elapsed().as_nanos() as f64 / 128.);
    }
    samples.sort_unstable_by(f64::total_cmp);
    let mean = samples.iter().sum::<f64>() / 4096.;
    let sd = (samples.iter().map(|n| (n - mean).powi(2)).sum::<f64>() / 4096.).sqrt();
    eprintln!(
        "transfer mean/p50/p95/p99/p999/sd ns: {mean:.2}/{:.2}/{:.2}/{:.2}/{:.2}/{sd:.2}",
        samples[2047], samples[3891], samples[4055], samples[4091]
    );
}
