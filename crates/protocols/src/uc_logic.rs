use super::{Kind::*, Parser, Pen, Report, aux, buttons20, le, signed};

fn unit_wheel(raw: u8) -> i32 {
    match raw {
        1 => 1,
        2 => -1,
        _ => 0,
    }
}

impl Parser {
    pub(super) fn uc(&mut self, data: &[u8]) -> Option<Report> {
        let d = data.first_chunk::<8>()?;
        let flags = d[1];
        let pad = || Some(aux(buttons20(&d[4..])?, 0));
        let p = match self.kind {
            Uc if flags == 0xc0 => return Some(Report::Out),
            Uc | UcTilt if flags & 0x40 != 0 => return pad(),
            UcV1 if flags == 0xe0 && d[3] == 1 => return pad(),
            UcV1 if flags == 0xe0 && d[3] == 0x10 => {
                return Some(self.state.wheel_only(signed(d[4])));
            }
            UcV1 if flags & 0x40 == 0 => return Some(Report::Out),
            Uc | UcV1 => Pen::basic(d)?,
            UcV2 if flags == 0xe0 => return pad(),
            UcV2 if flags == 0xf0 => return None,
            Huion if flags == 0xe0 => {
                let raw = buttons20(&d[4..])?;
                // Bit 12 belongs to the ring switch, not the express keys.
                let buttons = (raw & 0xfff) | ((raw >> 1) & 0x7f000) | ((raw & 0x1000) << 7);
                return Some(aux(buttons, 0));
            }
            Huion if flags == 0xf0 => {
                let delta = self.state.delta(d[5].checked_sub(1), 12)?;
                return Some(self.state.wheel_only(delta));
            }
            UcV2 | Huion => Pen::tilted(data)?,
            Inspiroy if matches!(flags, 0xe0 | 0xe3) => return pad(),
            Inspiroy if flags == 0xf1 => return Some(self.state.wheel_only(unit_wheel(d[5]))),
            Inspiroy if flags == 0 => return Some(Report::Out),
            Inspiroy if flags & 0x80 == 0 => return None,
            UcTilt | Inspiroy => {
                let d = data.first_chunk::<12>()?;
                Pen {
                    tilt: Some((signed(d[10]), -signed(d[11]))),
                    ..Pen::basic(d)?
                }
            }
            Giano | Kamvas if flags == 0xf1 => {
                return (d[3] == 1).then(|| self.state.wheel_only(unit_wheel(d[5])));
            }
            Giano | Kamvas if flags == 0xf0 => return Some(aux(d[4], signed(d[5]))),
            Giano | Kamvas if flags & 0x60 == 0x60 => return pad(),
            Giano | Kamvas => {
                let d = data.first_chunk::<12>()?;
                let mut p = Pen::basic(d)?;
                if self.kind == Kamvas {
                    p.x |= u32::from(d[4] & 1) << 16;
                    p.y = le(d[5], d[6]);
                    p.pressure = le(d[7], d[8]);
                } else {
                    p.x |= u32::from(d[8] & 1) << 16;
                    p.y |= u32::from(d[9] & 1) << 16;
                }
                p.tilt = Some((-signed(d[10]), -signed(d[11])));
                p
            }
            _ => return None,
        };
        Some(Report::Pen(p))
    }
}
