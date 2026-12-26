use super::*;

fn parse(name: &str, d: &[u8]) -> Option<Report> {
    Parser::new(name).unwrap().parse(d)
}

fn pen(r: Option<Report>) -> Pen {
    match r {
        Some(Report::Pen(p)) => p,
        _ => panic!("expected a pen sample, received {r:?}"),
    }
}

#[test]
fn registry_is_unambiguous() {
    let mut names = std::collections::BTreeSet::new();
    for &(name, kind, skip) in REGISTRY {
        let short = name.rsplit('.').next().unwrap();
        assert!(names.insert(short));
        for key in [short, name] {
            let p = Parser::new(key).unwrap();
            assert_eq!(p.kind, kind);
            assert_eq!(p.skip, skip);
        }
    }
    for bad in [
        "",
        "Fake.TabletReportParser",
        "OpenTabletDriver.Plugin.Tablet.Nope",
        "TabletReportParser.dll",
    ] {
        assert!(Parser::new(bad).is_none());
    }
}

#[test]
fn intuos_driver_prefix_and_lift() {
    let d = [0, 2, 0xcf, 0x78, 0x12, 4, 0, 0xff, 7, 5, 0];
    let expected = Some(Report::Pen(Pen {
        x: 0x1278,
        y: 4,
        pressure: 2047,
        buttons: 3,
        eraser: true,
        ..Pen::default()
    }));
    assert_eq!(parse("WacomDriverIntuosReportParser", &d), expected);
    assert_eq!(parse("IntuosReportParser", &d[1..]), expected);
    assert_eq!(parse("IntuosReportParser", &d), None);
    assert_eq!(
        parse("IntuosReportParser", &[2, 0x80, 0, 0, 0, 0, 0, 0, 0, 0]),
        Some(Report::Out)
    );
}

#[test]
fn intuos_legacy_tool_state_is_per_collection() {
    let mut parser = Parser::new("IntuosV1ReportParser").unwrap();
    let mut second = parser.clone();
    let tool = [2, 0xc2, 1, 0x80, 0, 0, 0, 0, 0, 0];
    let frame = [2, 0xe7, 1, 2, 3, 4, 0xff, 0xff, 0xff, 2];
    let twist = [2, 0xea, 0, 1, 0, 4, 0, 0, 0, 1];
    let out = [2, 0x80, 0, 0, 0, 0, 0, 0, 0, 0];
    assert!(parser.parse(&tool).is_none());
    let p = pen(parser.parse(&frame));
    assert_eq!(
        (p.x, p.y, p.pressure, p.buttons, p.eraser, p.tilt),
        (0x205, 0x608, 2047, 3, true, Some((63, 63)))
    );
    assert_eq!(pen(parser.parse(&twist)), Pen { x: 2, y: 9, ..p });
    assert!(!pen(second.parse(&frame)).eraser);
    assert_eq!(parser.parse(&out), Some(Report::Out));
    assert!(parser.parse(&twist).is_none());
    assert!(!pen(parser.parse(&frame)).eraser);
}

#[test]
fn pl_eraser_detection_resets_on_lift() {
    let mut parser = Parser::new("PLReportParser").unwrap();
    let pen_down = [2, 64, 3, 4, 0, 0, 1, 64];
    let side = [2, 64, 3, 4, 32, 0, 1, 64];
    assert!(!pen(parser.parse(&pen_down)).eraser);
    assert_eq!(pen(parser.parse(&side)).buttons, 2);
    assert_eq!(parser.parse(&[0; 8]), Some(Report::Out));
    assert!(pen(parser.parse(&side)).eraser);
}

#[test]
fn intuos_ring_and_relative_wheel() {
    let mut parser = Parser::new("IntuosProReportParser").unwrap();
    for (val, step) in [(71, 0), (0, 1), (70, -2)] {
        assert_eq!(
            parser.parse(&[3, 0, val | 128, 1, 3]),
            Some(aux(0x103u16, step))
        );
    }
    assert!(parser.parse(&[3, 0, 255, 1, 3]).is_none());
    assert_eq!(parser.parse(&[3, 0, 0, 0, 0]), Some(aux(0u8, 0)));
    assert_eq!(parser.parse(&[3, 0, 0x82, 0, 0]), Some(aux(0u8, 0)));
    assert_eq!(
        parse("IntuosV3ReportParser", &[0x11, 0xf0, 0, 3, 0x7f, 0]),
        Some(aux(0x3f0u16, -1))
    );
}

#[test]
fn wacom_touch_uses_bounded_subrecords() {
    let mut d = [0u8; 18];
    d[1] = 2;
    d[10] = 0x80;
    d[11] = 0xfa;
    let name = "Wacom64bAuxReportParser";
    assert_eq!(parse(name, &d), Some(aux(10u8, 0)));
    assert!(parse(name, &d[..17]).is_none());
    d[1] = 255;
    assert!(parse(name, &d).is_none());
    d[1] = 1;
    assert!(parse(name, &d).is_none());
}

#[test]
fn xp_layouts_and_control_frames() {
    let d = [
        2, 0xaf, 0xff, 1, 0x34, 0x12, 0xff, 0xff, 0x80, 0x7f, 1, 2, 0, 1,
    ];
    let p = pen(parse("XP_PenGen2ReportParser", &d));
    assert_eq!(
        p,
        Pen {
            x: 0x101ff,
            y: 0x21234,
            pressure: 16383,
            tilt: Some((-128, 127)),
            buttons: 3,
            eraser: true,
            ..Pen::default()
        }
    );
    assert!(parse("XP_PenGen2ReportParser", &d[..13]).is_none());
    assert_eq!(
        pen(parse("XP_PenOffsetPressureReportParser", &d)).pressure,
        8191
    );
    let name = "XP_PenReportParser";
    assert_eq!(pen(parse(name, &d[..8])).tilt, None);
    assert_eq!(pen(parse(name, &d[..10])).y, 0x1234);
    assert_eq!(pen(parse(name, &d[..12])).y, p.y);
    for mode in [0xb4, 0xf2, 0xf8] {
        assert!(parse(name, &[2, mode, 1, 0, 0, 0, 0, 0]).is_none());
    }
    assert_eq!(parse(name, &[2, 0xc0, 0, 0, 0, 0, 0, 0]), Some(Report::Out));
    assert_eq!(
        parse(name, &[2, 0xf0, 0x80, 1, 0xff, 0, 0, 2]),
        Some(aux(0xf0180u32, -1))
    );
}

#[test]
fn deco03_quadrature_is_stateful() {
    let mut parser = Parser::new("XP_PenDeco03ReportParser").unwrap();
    for (code, step) in [
        (0, 0),
        (64, 1),
        (192, 1),
        (128, 1),
        (0, 1),
        (128, -1),
        (128, 0),
    ] {
        assert_eq!(
            parser.parse(&[2, 0xf0, 0x41, 0, 0, 0, 0, code]),
            Some(aux(1u8, step))
        );
    }
}

#[test]
fn uc_logic_and_huion_signed_axes() {
    let d = [8, 0x8e, 1, 2, 3, 4, 5, 6, 3, 2, 128, 255];
    let g = pen(parse("GianoReportParser", &d));
    assert_eq!(
        (g.x, g.y, g.tilt, g.pressure),
        (0x10201, 0x403, Some((128, 1)), 0x605)
    );
    let k = pen(parse("KamvasOffsetReportParser", &d));
    assert_eq!((k.x, k.y, k.pressure), (0x10201, 0x504, 0x306));
    let p = pen(parse("UCLogicTiltReportParser", &d));
    assert_eq!((p.x, p.tilt, p.buttons), (0x201, Some((-128, 1)), 7));
    assert_eq!(
        pen(parse("UCLogicV2ReportParser", &d)).tilt,
        Some((-128, -1))
    );
    assert_eq!(
        parse("UCLogicReportParser", &[1, 0xc0, 0, 0, 0, 0, 0, 0]),
        Some(Report::Out)
    );
}

#[test]
fn wheel_packets_do_not_release_pad_buttons() {
    let mut parser = Parser::new("InspiroyReportParser").unwrap();
    assert_eq!(
        parser.parse(&[1, 0xe3, 0, 0, 5, 1, 0, 0]),
        Some(aux(261u16, 0))
    );
    assert_eq!(
        parser.parse(&[1, 0xf1, 0, 0, 0, 2, 0, 0]),
        Some(aux(261u16, -1))
    );
}

#[test]
fn individual_aux_transitions_ignore_invalid_masks() {
    let mut p = Parser::new("AcepenReportParser").unwrap();
    for (down, mask, expected) in [(1, 4, 4u8), (1, 8, 12), (0, 4, 8), (0, 8, 0)] {
        assert_eq!(
            p.parse(&[1, 0x42, 0, down, mask, 0, 0, 0, 0, 0, 0]),
            Some(aux(expected, 0))
        );
    }
    assert!(p.parse(&[1, 0x42, 0, 1, 0, 0, 0, 0, 0, 0, 0]).is_none());
    assert!(parse("GeniusReportParserV2", &[5, 0, 0, 255, 0, 0, 0, 0]).is_none());
}

#[test]
fn little_endian_roundtrip_all_pressure_values() {
    let mut p = Parser::new("TabletReportParser").unwrap();
    for pressure in 0..=u16::MAX {
        let [lo, hi] = pressure.to_le_bytes();
        let sample = pen(p.parse(&[1, 2, hi, lo, lo, hi, lo, hi]));
        assert_eq!(
            (sample.x, sample.y, sample.pressure),
            (
                u32::from(pressure.swap_bytes()),
                u32::from(pressure),
                u32::from(pressure)
            )
        );
    }
}

#[test]
fn extended_contacts_update_atomically() {
    let mut p = extended::ExtendedParser::new("Wacom64bAuxReportParser").unwrap();
    let frame = [
        2, 2, 2, 1, 0x12, 0x34, 0x56, 0, 0, 0, 17, 1, 0x89, 0xab, 0xcd, 0, 0, 0,
    ];
    let contacts = p.parse(&frame).unwrap().contacts.unwrap();
    assert_eq!(contacts[0], Some((0x125, 0x346)));
    assert_eq!(contacts[15], Some((0x89c, 0xabd)));
    let mut truncated = frame;
    truncated[3] = 0x20;
    assert!(p.parse(&truncated[..17]).is_none());
    let mask = [2, 1, 0x81, 1, 0];
    let contacts = p.parse(&mask).unwrap().contacts.unwrap();
    assert_eq!(contacts[0], Some((0x125, 0x346)));
    assert_eq!(contacts[15], None);
    let release = [2, 1, 2, 0x20, 0, 0, 0, 0, 0, 0];
    assert_eq!(p.parse(&release).unwrap().contacts.unwrap(), &[None; 16]);
}

#[test]
fn extended_rotation_is_carried_until_legacy_tool_lift() {
    let mut p = extended::ExtendedParser::new("IntuosV1ReportParser").unwrap();
    let pen = [2, 0xe7, 1, 2, 3, 4, 0xff, 0xff, 0xff, 2];
    let twist = [2, 0xea, 0, 1, 0, 4, 2, 0x80, 0, 1];
    assert_eq!(p.parse(&pen).unwrap().rotation, Some(0));
    assert_eq!(p.parse(&twist).unwrap().rotation, Some(-10));
    assert_eq!(p.parse(&pen).unwrap().rotation, Some(-10));
    p.parse(&[2, 0x80, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(p.parse(&pen).unwrap().rotation, Some(0));
}

/// Deterministic stateful fuzz smoke test. Include every short length, even
/// when no device in the catalogue uses it, and every two-byte header.
#[test]
fn arbitrary_frames_are_total_and_bounded() {
    let mut buf = [0u8; 1101];
    let mut seed = 0xa8341c9fu32;
    for name in Parser::names() {
        let mut p = Parser::new(name).unwrap();
        let mut ext = extended::ExtendedParser::new(name).unwrap();
        for len in 0..=buf.len() {
            let changing = len.min(64);
            for b in &mut buf[..changing] {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                *b = seed as u8;
            }
            let primary = p.parse(&buf[..len]);
            if len < 2 {
                assert!(primary.is_none());
            }
            assert_eq!(
                primary,
                ext.parse(&buf[..len]).and_then(|r| r.primary),
                "{name} len={len}"
            );
        }
        for h in 0..=u16::MAX {
            buf[p.skip..p.skip + 2].copy_from_slice(&h.to_le_bytes());
            assert_eq!(
                p.parse(&buf[..64]),
                ext.parse(&buf[..64]).and_then(|r| r.primary),
                "{name} header={h:04x}"
            );
        }
    }
}
