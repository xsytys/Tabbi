use super::{Kind::*, Parser, Pen, Report, aux, buttons20, signed};

// XP-Pen multiplexes auxiliary frames, proximity changes and pen samples on
// the same endpoint. Some models change only the offset of one field.
impl Parser {
    pub(super) fn xp(&mut self, data: &[u8]) -> Option<Report> {
        let d = data.first_chunk::<8>()?;
        let flags = d[1];
        match self.kind {
            XpDedicated => return xp_aux(d, 1),
            Xence if flags & 0xf0 == 0xf0 => return xp_aux(d, 2),
            Xence if flags & 0x20 == 0 => return None,
            Xence => {
                let d = data.first_chunk::<10>()?;
                return Some(Report::Pen(Pen {
                    eraser: flags & 0x40 != 0,
                    tilt: Some((signed(d[8]), signed(d[9]))),
                    ..Pen::basic(d)?
                }));
            }
            _ if flags == 0xc0 => return Some(Report::Out),
            XpDeco if flags == 0xf0 => {
                let old = std::mem::replace(&mut self.state.deco_wheel, d[7]);
                let delta = match (old, d[7]) {
                    (0x80, 0) | (0, 0x40) | (0x40, 0xc0) | (0xc0, 0x80) => 1,
                    (0x40, 0) | (0xc0, 0x40) | (0x80, 0xc0) | (0, 0x80) => -1,
                    _ => 0,
                };
                return Some(aux(d[2] & 0x3f, delta));
            }
            XpOffsetAux if flags & 0x20 != 0 => return xp_aux(d, 4),
            XpGen2 if flags == 0xf0 => return xp_aux(d, 2),
            XpGen2 if flags & 0xf0 != 0xa0 => return None,
            Xp | XpPressure if matches!(flags, 0xb4 | 0xf2 | 0xf8) => return None,
            Xp | XpPressure if flags & 0x10 != 0 => return xp_aux(d, 2),
            _ => {}
        }
        let mut p = Pen::basic(d)?;
        if data.len() >= 10 || self.kind == XpPressure {
            p.buttons &= 3;
            p.eraser = flags & 8 != 0;
        }
        if let Some(t) = data.first_chunk::<10>() {
            p.tilt = Some((signed(t[8]), signed(t[9])));
            if matches!(self.kind, XpPressure | XpGen2) {
                p.pressure &= 0x1fff;
            }
        }
        if self.kind != XpOffsetAux
            && let Some(t) = data.first_chunk::<12>()
        {
            p.x |= u32::from(t[10]) << 16;
            p.y |= u32::from(t[11]) << 16;
        }
        if self.kind == XpGen2 {
            p.pressure |= u32::from(data.get(13)? & 1) << 13;
        }
        Some(Report::Pen(p))
    }
}
fn xp_aux(d: &[u8; 8], offset: usize) -> Option<Report> {
    let buttons = buttons20(d.get(offset..)?)?;
    let wheel = match d[7] & 3 {
        1 | 3 => 1,
        2 => -1,
        _ => 0,
    };
    Some(aux(buttons, wheel))
}
