use std::{hint::black_box, time::Instant};
use tabbi::{
    catalog::catalog,
    config::{Profile, Rect},
    pipeline::{Monitor, Pipeline},
};
use tabbi_protocols::{Parser, Report};
fn main() {
    let model = catalog()
        .into_iter()
        .find(|m| m.name == "Wacom CTL-472")
        .unwrap();
    let s = model.specifications;
    let mut p = Pipeline::new(
        Profile::default(),
        s.digitizer,
        s.pen.max_pressure,
        &[Monitor {
            name: String::new(),
            rect: Rect {
                x: 0.,
                y: 0.,
                w: 1920.,
                h: 1080.,
            },
            primary: true,
        }],
    );
    let mut parser = Parser::new(&model.digitizer_identifiers[0].report_parser).unwrap();
    let mut packet = [2u8, 193, 10, 5, 0, 9, 65, 0, 0, 0];
    let mut ns = Vec::with_capacity(4096);
    let mut count = 0;
    for _ in 0..4096 {
        let start = Instant::now();
        for _ in 0..128 {
            packet[2] = packet[2].wrapping_add(1u8);
            if let Some(Report::Pen(raw)) = parser.parse(black_box(&packet))
                && black_box(p.map_live(raw)).is_some()
            {
                count += 1
            }
        }
        ns.push(start.elapsed().as_nanos() as f64 / 128.);
    }
    assert_eq!(count, 4096 * 128);
    ns.sort_by(f64::total_cmp);
    let avg = ns.iter().sum::<f64>() / 4096.;
    let sd = (ns.iter().map(|n| (n - avg).powi(2)).sum::<f64>() / 4096.).sqrt();
    println!(
        "CTL-472 parse + map (ns, 4096 batches x128): mean {avg:.2}, p95 {:.2}, p99 {:.2}, jitter {sd:.2}, accepted {count}",
        ns[3891], ns[4055]
    );
}
