//! Offline comparison against a clean checkout of the pinned OTD reference.
use std::{
    fmt::Write,
    io::Write as IoWrite,
    process::{Command, Stdio},
};
use tabbi_protocols::{Parser, Report};

fn format_sample(report: Option<Report>) -> String {
    match report {
        Some(Report::Pen(p)) => {
            let tilt = p
                .tilt
                .map_or_else(|| "-".into(), |(x, y)| format!("{x},{y}"));
            let keys = p.aux.map_or_else(|| "-".into(), |k| k.to_string());
            format!(
                "P {} {} {} {} {} {tilt} {keys} {}",
                p.x,
                p.y,
                p.pressure,
                p.buttons,
                u8::from(p.eraser),
                p.wheel
            )
        }
        Some(Report::Aux { buttons, wheel }) => format!("A {buttons} {wheel}"),
        Some(Report::Out) => "Out".into(),
        None => "-".into(),
    }
}

// Only valid-length records may reach the original unaligned reads.
// Vary protocol headers independently of test coordinates and pressure.
fn samples(name: &str) -> Vec<Vec<u8>> {
    let short = name.rsplit('.').next().unwrap();
    let mut list = Vec::new();
    let mut push = |len: usize, headers: &[&[u8]]| {
        for &head in headers {
            for seed in [0x12u8, 0x68, 0x9a] {
                let mut d: Vec<_> = (0..len)
                    .map(|i| seed.wrapping_add((i * 37) as u8))
                    .collect();
                d[..head.len()].copy_from_slice(head);
                if short.starts_with("WacomDriver") || short == "SkipByteTabletReportParser" {
                    d.insert(0, 0x7f)
                }
                list.push(d);
            }
        }
    };
    match short.trim_start_matches("WacomDriver") {
        "TabletReportParser" | "SkipByteTabletReportParser" | "AuxReportParser" => {
            push(8, &[&[2, 0x8e]])
        }
        "TiltTabletReportParser" => push(12, &[&[2, 0x8e]]),
        "XP_PenReportParser" | "XP_PenOffsetPressureReportParser" | "XP_PenDeco03ReportParser" => {
            for len in [8, 10, 12] {
                push(len, &[&[2, 0xae], &[2, 0xc0], &[2, 0xf0]])
            }
        }
        "XP_PenOffsetAuxReportParser" => push(8, &[&[2, 0x81], &[2, 0xa0]]),
        "XP_PenGen2ReportParser" => push(14, &[&[2, 0xaf], &[2, 0xf0], &[2, 0xc0], &[2, 0xf8]]),
        "XP_PenDedicatedAuxReportParser" => push(8, &[&[3, 1]]),
        "XenceLabsReportParser" => push(10, &[&[2, 0x6a], &[2, 0xf1]]),
        "UCLogicReportParser"
        | "UCLogicTiltReportParser"
        | "UCLogicV2ReportParser"
        | "HuionTiltReportParser" => push(12, &[&[2, 0x8b], &[2, 0xe0]]),
        "UCLogicV1ReportParser" => push(
            8,
            &[&[2, 0xc7], &[2, 0xe0, 0, 1], &[2, 0xe0, 0, 16], &[2, 0]],
        ),
        "InspiroyReportParser" => push(
            12,
            &[&[2, 0x8e], &[2, 0xe3], &[2, 0xf1, 0, 0, 0, 2], &[2, 0]],
        ),
        "GianoReportParser" | "KamvasOffsetReportParser" => push(
            14,
            &[&[2, 0x8f], &[2, 0xe0], &[2, 0xf0], &[2, 0xf1, 0, 1, 0, 2]],
        ),
        "IntuosReportParser" => push(10, &[&[2, 0xcf], &[2, 0x80], &[2, 0]]),
        "IntuosV1ReportParser" => push(10, &[&[2, 0xe7], &[2, 0x80], &[3]]),
        "IntuosV2ReportParser" => push(
            64,
            &[&[0x10, 0x37], &[0x1e, 0x20, 0x3e], &[0x11, 1, 0, 1, 0x80]],
        ),
        "IntuosV3ReportParser" => push(
            64,
            &[&[0x1f, 1, 0x67], &[0x1e, 0, 0x6f], &[0x11, 3, 0, 2, 127, 0]],
        ),
        "Intuos3ReportParser" | "Intuos3ExtraAuxReportParser" | "CintiqV1ReportParser" => {
            push(10, &[&[2, 0xe6], &[0x10, 0xa7], &[0x0c]])
        }
        "Intuos4ReportParser" => push(10, &[&[2, 0xe7], &[0x0c, 0x81, 1]]),
        "IntuosProReportParser" => push(10, &[&[2, 0xa5], &[3, 0, 0x8a, 1]]),
        "Wacom64bAuxReportParser" => {
            push(64, &[&[2, 1, 0x80], &[2, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0x80]])
        }
        "BambooV2AuxReportParser" => push(20, &[&[2, 3, 0, 1, 0x81]]),
        "BambooPadReportParser" => push(32, &[&[0x10, 1, 0x0a], &[0x10, 6]]),
        "GraphireReportParser" | "BambooReportParser" => {
            push(9, &[&[2, 0xa7], &[2, 0, 0, 0, 0, 0, 0, 0x48]])
        }
        "PLReportParser" => push(8, &[&[2, 0x41], &[2, 0]]),
        "PTUReportParser" => push(8, &[&[2, 0x36]]),
        "VeikkTiltReportParser" | "VeikkReportParser" => push(
            13,
            &[
                &[2, 0x41, 0xa7],
                &[2, 0x42, 1, 1],
                &[2, 0x42, 3, 1, 2],
                &[2, 0x43, 0],
            ],
        ),
        "VeikkA15ReportParser" => push(9, &[&[2, 0x41, 0xa7], &[2, 0x42, 1, 1]]),
        "VeikkV1ReportParser" => push(9, &[&[2, 0x41, 0xae], &[3, 1, 0x19, 0x1d]]),
        "GeniusReportParser" => push(8, &[&[0x10, 0x0f]]),
        "GeniusReportParserV2" => push(8, &[&[2], &[5, 0, 0, 22]]),
        "LifetecReportParser" => push(8, &[&[2]]),
        "SilvercrestReportParser" => push(8, &[&[2], &[10, 12, 255, 1]]),
        "BostoReportParser" => push(10, &[&[1, 0x22], &[1, 0]]),
        "WoodPadReportParser" => push(14, &[&[1, 4, 3, 0, 0, 67, 4, 0, 0, 31]]),
        "FmaReportParser" => push(12, &[&[1, 0x2e], &[1, 0]]),
        "RobotPenReportParser" => push(64, &[&[1, 0x42], &[1, 0x43]]),
        "AcepenReportParser" => push(11, &[&[1, 0x41, 0xa7], &[1, 0x42, 1, 1, 16]]),
        "XENXReportParser" => push(64, &[&[1, 0x47], &[1, 0], &[2, 1, 0, 0]]),
        "TenMoonReportParser" => push(
            16,
            &[
                &[1, 4, 4, 4, 4, 0, 2, 0, 0, 6, 0, 255],
                &[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xab, 0x33],
            ],
        ),
        _ => panic!("missing fixture for {name}"),
    }
    list
}

fn extended(input: &mut String, rust: &mut Vec<String>, name: &str, d: &[u8]) {
    let mut parser = tabbi_protocols::extended::ExtendedParser::new(name).unwrap();
    let Some(r) = parser.parse(d) else { return };
    let mut compare = |field: &str, expected: String| {
        write!(input, "{name} ").unwrap();
        for byte in d {
            write!(input, "{byte:02x}").unwrap();
        }
        writeln!(input, " {field}").unwrap();
        rust.push(expected);
    };
    if let Some(m) = r.mouse {
        compare(
            "mouse",
            format!("{} {} {} {}", m.x, m.y, m.buttons, m.scroll),
        );
    }
    if let Some(t) = r.tool {
        compare(
            "tool",
            format!("{} {} {}", t.serial, t.id, u8::from(t.eraser)),
        );
    }
    if let Some(p) = r.proximity {
        compare("proximity", format!("{} {}", u8::from(p.near), p.distance));
    }
    if let Some(contacts) = r.contacts {
        let points = contacts
            .iter()
            .enumerate()
            .filter_map(|(i, p)| p.map(|(x, y)| format!("{i},{x},{y}")))
            .collect::<Vec<_>>();
        if !points.is_empty() {
            compare("touch", points.join(" "));
        }
    }
    if let Some(v) = r.rotation {
        compare("rotation", v.to_string());
    }
    if let Some(v) = r.ring.and_then(|ring| ring.position) {
        compare("ring", v.to_string());
    }
    if let Some(v) = r.second_wheel {
        compare("wheel2", v.to_string());
    }
}

#[test]
#[ignore = "requires PowerShell 7 and a clean, trusted OTD v0.6.8.1 checkout"]
fn compare_with_otd_v0681() {
    let mut input = String::new();
    let mut rust = Vec::new();
    for name in Parser::names() {
        for d in samples(name) {
            write!(&mut input, "{name} ").unwrap();
            for byte in &d {
                write!(&mut input, "{byte:02x}").unwrap();
            }
            input.push('\n');
            rust.push(format_sample(Parser::new(name).unwrap().parse(&d)));
            extended(&mut input, &mut rust, name, &d);
        }
    }
    for (short, head) in [
        ("BambooReportParser", &[2, 0xc7, 2, 3, 4, 5, 0, 3][..]),
        ("GraphireReportParser", &[2, 0xc3, 2, 3, 4, 5, 0, 1]),
        ("GeniusReportParser", &[0x11, 7, 0, 1, 2, 3, 255]),
        ("Intuos3ReportParser", &[2, 0xf0, 4, 2, 1, 4, 0, 0, 0x39, 3]),
        (
            "Intuos4ReportParser",
            &[2, 0xec, 4, 2, 1, 4, 0x1b, 0x40, 0, 10],
        ),
        (
            "IntuosV1ReportParser",
            &[2, 0xc2, 2, 0x82, 4, 5, 6, 7, 8, 9],
        ),
        (
            "IntuosV2ReportParser",
            &[0x21, 0, 1, 1, 2, 3, 4, 5, 0, 0, 16, 1, 9, 10, 11, 12],
        ),
        ("IntuosV2ReportParser", &[0xd2, 0, 2, 1, 9, 10, 5, 4]),
        (
            "Wacom64bAuxReportParser",
            &[2, 2, 2, 1, 0x12, 0x34, 0x56, 0, 0, 0, 17, 1, 8, 9, 10],
        ),
        ("HuionTiltReportParser", &[2, 0xf0, 0, 0, 0, 10]),
        ("KamvasOffsetReportParser", &[2, 0xf1, 0, 2, 0, 2]),
        ("XP_PenReportParser", &[2, 0xf0, 0, 0, 0, 0, 0, 0x20]),
    ] {
        let name = Parser::names()
            .find(|full| full.rsplit('.').next() == Some(short))
            .unwrap();
        let mut d = [0u8; 64];
        d[..head.len()].copy_from_slice(head);
        let count = rust.len();
        extended(&mut input, &mut rust, name, &d);
        assert!(rust.len() > count, "missing extended report for {short}");
    }
    let mut child = Command::new("pwsh")
        .args([
            "-NonInteractive",
            "-NoProfile",
            "-File",
            "tests/reference.ps1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("requires PowerShell 7");
    let mut stdin = child.stdin.take().unwrap();
    let output = std::thread::scope(|s| {
        let bytes = input.as_bytes();
        let writer = s.spawn(move || stdin.write_all(bytes));
        let result = child.wait_with_output().unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        writer.join().unwrap().unwrap();
        result
    });
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        text.lines().count(),
        rust.len(),
        "reference emitted unexpected output"
    );
    for ((line, got), expected) in input.lines().zip(&rust).zip(text.lines()) {
        assert_eq!(got, expected, "input: {line}");
    }
    println!(
        "{} original/Rust comparisons across {} classes",
        rust.len(),
        Parser::names().len()
    );
}
