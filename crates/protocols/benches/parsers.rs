//! Run with --otd for a comparison against .tools/otd, see docs/PROTOCOLS.md.
#![forbid(unsafe_code)]
use std::{
    env,
    fmt::Write,
    hint::black_box,
    io::Write as IoWrite,
    process::{Command, Stdio},
    time::Instant,
};
use tabbi_protocols::{Parser, Report};

struct Case {
    class: &'static str,
    packet: Vec<u8>,
    batch: usize,
    count: usize,
}

impl Case {
    fn new(name: &str, header: &[u8], len: usize, batch: usize) -> Self {
        let mut packet = vec![0; len];
        packet[..header.len()].copy_from_slice(header);
        let class = Parser::names()
            .find(|full| full.rsplit('.').next() == Some(name))
            .unwrap();
        Self {
            class,
            packet,
            batch,
            count: if batch == 1 { 65536 } else { 4096 },
        }
    }

    fn measure(&self) -> (u32, Vec<f64>) {
        let mut parser = Parser::new(self.class).unwrap();
        let mut packet = self.packet.clone();
        let mut ticks = Vec::with_capacity(self.count);
        for _ in 0..65536 {
            black_box(parser.parse(black_box(&packet)));
        }
        let mut checksum = 0u32;
        for _ in 0..self.count {
            let start = Instant::now();
            for _ in 0..self.batch {
                packet[2] = packet[2].wrapping_add(1);
                let Some(Report::Pen(p)) = black_box(parser.parse(black_box(&packet))) else {
                    panic!("expected pen")
                };
                checksum = checksum.wrapping_add(p.x + p.pressure);
            }
            ticks.push(start.elapsed().as_nanos() as f64);
        }
        (checksum, ticks)
    }

    fn stats(&self, runtime: &str, mut ticks: Vec<f64>) {
        assert_eq!(self.count, ticks.len());
        ticks.sort_unstable_by(f64::total_cmp);
        let mean = ticks.iter().sum::<f64>() / self.count as f64;
        let sd = (ticks.iter().map(|n| (n - mean).powi(2)).sum::<f64>() / self.count as f64).sqrt();
        let p = |permille| ticks[(self.count * permille as usize).div_ceil(1000) - 1];
        let k = self.batch as f64;
        println!(
            "{runtime},{},{},{},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2}",
            self.class.rsplit('.').next().unwrap(),
            self.batch,
            self.count,
            mean / k,
            p(500) / k,
            p(950) / k,
            p(990) / k,
            p(999) / k,
            sd / k
        );
    }
}

fn reference(cases: &[Case]) -> Vec<(u32, Vec<f64>)> {
    let mut input = String::new();
    for case in cases {
        write!(input, "{} ", case.class).unwrap();
        for b in &case.packet {
            write!(input, "{b:02x}").unwrap();
        }
        writeln!(input, " {} {}", case.batch, case.count).unwrap();
    }
    let mut child = Command::new("pwsh")
        .args([
            "-NonInteractive",
            "-NoProfile",
            "-File",
            "tests/reference.ps1",
            "-Benchmark",
        ])
        .env("DOTNET_TieredCompilation", "0")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("requires PowerShell 7");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text.lines().count(), cases.len());
    text.lines()
        .map(|line| {
            let mut parts = line.split_whitespace();
            let checksum = parts.next().unwrap().parse::<u32>().unwrap();
            let frequency = parts.next().unwrap().parse::<f64>().unwrap();
            let data = parts
                .map(|t| t.parse::<f64>().unwrap() * 1e9 / frequency)
                .collect();
            (checksum, data)
        })
        .collect()
}

fn main() {
    if !env::args().any(|arg| arg == "--bench") {
        return;
    }
    let mut cases = Vec::new();
    for batch in [1, 128] {
        cases.extend([
            Case::new(
                "IntuosReportParser",
                &[2, 0xc3, 22, 10, 16, 17, 255, 1],
                10,
                batch,
            ),
            Case::new(
                "XP_PenReportParser",
                &[2, 0xa3, 22, 10, 16, 17, 255, 1, 232, 15],
                12,
                batch,
            ),
            Case::new(
                "GianoReportParser",
                &[8, 0x83, 22, 10, 16, 17, 255, 1, 0, 0, 232, 15],
                12,
                batch,
            ),
            Case::new(
                "IntuosV2ReportParser",
                &[16, 0x23, 22, 10, 0, 16, 17, 0, 255, 1, 232, 15],
                192,
                batch,
            ),
        ]);
    }
    let comparison = env::args()
        .any(|arg| arg == "--otd")
        .then(|| reference(&cases));
    println!("engine,class,batch,samples,mean_ns,p50_ns,p95_ns,p99_ns,p999_ns,stddev_ns");
    for (i, c) in cases.iter().enumerate() {
        let (checksum, ticks) = c.measure();
        if let Some(data) = &comparison {
            assert_eq!(checksum, data[i].0);
            c.stats("OTD", data[i].1.clone());
        }
        c.stats("Tabbi", ticks);
    }
}
