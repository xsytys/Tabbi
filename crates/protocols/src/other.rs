use super::{Kind::*, Parser, Pen, Report, aux, le, signed, signed16};

impl Parser {
    pub(super) fn veikk(&mut self, data: &[u8]) -> Option<Report> {
        let &[id, mode, kind] = data.first_chunk()?;
        if self.kind == VeikkV1 {
            if id == 3 {
                data.first_chunk::<8>()?;
                let mut buttons = 0u32;
                for code in &data[2..] {
                    let bit = match code {
                        0x3e => 0,
                        0x0c => 1,
                        0x2c => 2,
                        0x19 if mode == 0 => 3,
                        0x06 => 4,
                        0x19 => 5,
                        0x1d => 6,
                        0x16 => 7,
                        0x2e => 8,
                        0x2d => 9,
                        0x30 => 10,
                        0x2f => 11,
                        _ => continue,
                    };
                    buttons |= 1 << bit;
                }
                return Some(aux(buttons, 0));
            }
            return match (mode, kind) {
                (0x41, 0xa0..=0xaf) => Some(Report::Pen(Pen::basic(&data[1..])?)),
                (0x41, 0xc0) if data.len() >= 8 => Some(Report::Out),
                _ => None,
            };
        }
        let d = data.first_chunk::<9>()?;
        let tilt = self.kind == VeikkTilt;
        if mode == 0x43 || (tilt && !matches!(mode, 0x41 | 0x42)) {
            return None;
        }
        if tilt && mode == 0x41 && kind == 0xc0 {
            return Some(Report::Out);
        }
        if (tilt && mode == 0x41) || (!tilt && kind & 0x20 != 0) {
            let mut p = if self.kind == VeikkA15 {
                Pen::basic(&d[1..])?
            } else {
                Pen::wide(&data[1..])?
            };
            p.buttons &= 3;
            if tilt {
                let t = data.first_chunk::<13>()?;
                p.tilt = Some((signed(t[11]), signed(t[12])));
            }
            return Some(Report::Pen(p));
        }
        let active = d[3] & 1 != 0;
        if kind == 3 && self.kind != VeikkA15 {
            let wheel = match d[4] & 3 {
                2 | 3 => 1,
                1 => -1,
                _ => 0,
            };
            return Some(self.state.wheel_only(if active { wheel } else { 0 }));
        }
        if kind == 1 || tilt {
            return Some(aux(if active { le(d[4], d[5] & 15) } else { 0 }, 0));
        }
        None
    }

    pub(super) fn other(&mut self, data: &[u8]) -> Option<Report> {
        let d = data.first_chunk::<8>()?;
        let flags = d[1];
        let p = match (self.kind, d[0]) {
            (Genius, 0x10) => Pen::basic(d)?,
            (Lifetec | GeniusV2 | Silvercrest, 2) => Pen {
                x: le(d[1], d[2]),
                y: le(d[3], d[4]),
                pressure: if self.kind == Lifetec || d[5] & 4 != 0 {
                    le(d[6], d[7])
                } else {
                    0
                },
                buttons: u32::from((d[5] >> 3) & 3),
                ..Pen::default()
            },
            (GeniusV2, 5) => {
                let key = match d[3] {
                    0 => 0,
                    1..=24 => 1u16 << ((d[3] - 1) / 2),
                    _ => return None,
                };
                return Some(aux(key, 0));
            }
            (Silvercrest, 0x0a) => {
                let buttons = ((flags >> 2) & 7) | (u8::from(d[3] == 1) << 3);
                return Some(aux(buttons, signed(d[2])));
            }
            (Bosto, _) if flags == 0 => return Some(Report::Out),
            (Bosto, _) => Pen {
                buttons: u32::from(((flags >> 5) & 1) | (flags & 2)),
                ..Pen::basic(d)?
            },
            (WoodPad, _) => {
                let d = data.first_chunk::<14>()?;
                if d[9] & 3 != 3 {
                    return None;
                }
                Pen {
                    x: le(d[1], d[2]),
                    y: le(d[5], d[6]),
                    pressure: if d[9] & 4 != 0 { le(d[10], d[11]) } else { 0 },
                    buttons: u32::from((d[9] >> 3) & 3),
                    tilt: Some((i32::from(d[12]), i32::from(d[13]))),
                    ..Pen::default()
                }
            }
            (Fma, 1) => {
                let d = data.first_chunk::<12>()?;
                if flags & 0x20 == 0 {
                    return Some(Report::Out);
                }
                let degrees = |lo, hi| (f64::from(signed16(lo, hi)) / 100.0).round() as i32;
                Pen {
                    buttons: u32::from((flags >> 1) & 3),
                    eraser: flags & 8 != 0,
                    tilt: Some((degrees(d[8], d[9]), degrees(d[10], d[11]))),
                    ..Pen::basic(d)?
                }
            }
            (RobotPen, _) => {
                let d = data.first_chunk::<12>()?;
                if flags != 0x42 {
                    return Some(Report::Out);
                }
                Pen {
                    x: le(d[6], d[7]),
                    y: le(d[8], d[9]),
                    pressure: le(d[10], d[11]),
                    buttons: u32::from((d[11] >> 1) & 1),
                    ..Pen::default()
                }
            }
            (Acepen, _) if flags == 0x41 && d[2] & 0xf0 == 0xa0 => {
                let d = data.first_chunk::<11>()?;
                Pen {
                    buttons: u32::from((d[2] >> 1) & 3),
                    tilt: Some((i32::from(d[9]), i32::from(d[10]))),
                    ..Pen::basic(&d[1..])?
                }
            }
            (Acepen, _) if flags == 0x42 && d[4].is_power_of_two() => {
                let bit = u64::from(d[4]);
                let keys = if d[3] & 1 != 0 {
                    self.state.buttons | bit
                } else {
                    self.state.buttons & !bit
                };
                return Some(aux(keys, 0));
            }
            (Xenx, 1) if flags == 0 => return Some(Report::Out),
            (Xenx, 1) => Pen {
                eraser: flags & 0x40 != 0,
                buttons: u32::from((flags >> 1) & 3),
                ..Pen::basic(d)?
            },
            (Xenx, 2) => {
                let mut keys = 0u16;
                for (i, &byte) in data.get(2..12)?.iter().enumerate() {
                    if byte != 0 {
                        keys |= 1 << i;
                    }
                }
                return Some(aux(keys, 0));
            }
            (TenMoon, _) => return ten_moon(data),
            _ => return None,
        };
        Some(Report::Pen(p))
    }
}

fn ten_moon(data: &[u8]) -> Option<Report> {
    let d = data.first_chunk::<12>()?;
    if d[11] != 0xff {
        let v = !d[11];
        let keys = match *data.get(12)? {
            0x31 => 1u16,
            0x33 => (u16::from(v.reverse_bits() & 31) << 1) | (u16::from(v & 7) << 9),
            0x23 => 1 << 6,
            0x32 => 1 << 7,
            0x13 => 1 << 8,
            _ => 0,
        };
        return Some(aux(keys, 0));
    }
    let raw = le(d[6], d[5]);
    let offset = if d[9] & 6 != 0 { 50 } else { 0 };
    Some(Report::Pen(Pen {
        x: le(d[2], d[1]),
        y: signed16(d[4], d[3]).max(0) as u32,
        pressure: (0x672u32 + offset).saturating_sub(raw),
        buttons: u32::from((d[9] >> 2) & 1) | (u32::from(d[9] & 6 == 6) << 1),
        ..Pen::default()
    }))
}
