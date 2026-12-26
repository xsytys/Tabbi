use super::{Kind::*, Parser, Pen, Report, State, aux, le, signed, signed16};

impl Parser {
    pub(super) fn wacom(&mut self, data: &[u8]) -> Option<Report> {
        let &[id, flags] = data.first_chunk()?;
        match (self.kind, id) {
            (Intuos, 2) if flags & 0x40 != 0 => {
                let mut p = Pen::basic(data)?;
                p.buttons &= 3;
                p.eraser = flags & 8 != 0;
                Some(Report::Pen(p))
            }
            (Intuos, 2) if flags == 0x80 && data.len() >= 8 => Some(Report::Out),
            (V1 | I3 | I3Extra | I4 | Pro | Cintiq, 2 | 0x10) => self.legacy_tool(data),
            (V1 | I3 | I3Extra, 3) => Some(aux(*data.get(4)?, 0)),
            (Cintiq, 0x0c) => {
                let d = data.first_chunk::<10>()?;
                let buttons = u32::from(d[5] & 1)
                    | (u32::from(d[6]) << 1)
                    | (u32::from(d[7] & 1) << 10)
                    | (u32::from(d[8]) << 11)
                    | (u32::from(d[9] & 3) << 20);
                Some(aux(buttons, 0))
            }
            (I3 | I3Extra, 0x0c) => {
                let d = data.first_chunk::<7>()?;
                let bits = if self.kind == I3Extra { 5 } else { 4 };
                let mask = (1u16 << bits) - 1;
                Some(aux(
                    (u16::from(d[5]) & mask) | ((u16::from(d[6]) & mask) << bits),
                    0,
                ))
            }
            (I4, 0x0c) => {
                let d = data.first_chunk::<4>()?;
                self.state.ring_aux(d[3], d[2], d[1])
            }
            (Pro, 3) => {
                let d = data.first_chunk::<5>()?;
                self.state.ring_aux(d[4], d[3], d[2])
            }
            (V2, 0x11) | (BambooV2, 2) => {
                let d = data.first_chunk::<5>()?;
                self.state.ring_aux(d[1], d[3], d[4])
            }
            (V2, 0x10 | 0x1e) => {
                let offset = usize::from(id == 0x1e);
                let d = data.get(offset..)?.first_chunk::<12>()?;
                let mut p = Pen::wide(d)?;
                if offset != 0 {
                    p.buttons = u32::from((d[1] >> 1) & 7);
                }
                p.eraser = d[1] & 0x10 != 0;
                p.tilt = Some((signed(d[10]), signed(d[11])));
                Some(Report::Pen(p))
            }
            (V3, 0x11) => {
                let d = data.first_chunk::<6>()?;
                let keys = u16::from(d[1]);
                let middle = u16::from(d[3]);
                let buttons =
                    (keys & 15) | ((middle & 1) << 4) | ((keys & 0xf0) << 1) | ((middle & 2) << 8);
                Some(aux(buttons, signed(d[4] << 1) >> 1))
            }
            (V3, 0x1e) => {
                let d = data.first_chunk::<15>()?;
                let mut p = Pen::wide(&d[1..])?;
                p.buttons = u32::from((d[2] >> 1) & 7);
                p.eraser = d[2] & 0x20 != 0;
                p.tilt = Some((signed16(d[11], d[12]), signed16(d[13], d[14])));
                Some(Report::Pen(p))
            }
            (V3, 0x1f) if flags == 1 => {
                let d = data.first_chunk::<12>()?;
                let mut p = Pen::basic(&d[1..])?;
                p.buttons &= 3;
                p.eraser = d[2] & 0x20 != 0;
                // The short V3 layout uses one's complement for negative tilts.
                let angle = |v: u8| {
                    if v & 0x80 != 0 {
                        i32::from(v) - 255
                    } else {
                        i32::from(v)
                    }
                };
                p.tilt = Some((angle(d[9]), angle(d[11])));
                Some(Report::Pen(p))
            }
            (Wacom64, _) => {
                // Declared subpacket count must fit in the frame. Contact and
                // mask records alone must not release held express keys.
                if *data.get(2)? == 0x81 {
                    return None;
                }
                let (chunks, _) = data.get(2..2 + usize::from(flags) * 8)?.as_chunks::<8>();
                let keys = chunks.iter().rfind(|chunk| chunk[0] == 0x80)?;
                Some(aux(keys[1] & 15, 0))
            }
            (Bamboo | Graphire, 2) => self.bamboo(data),
            (BambooPad, 0x10) if flags == 1 => {
                let mut p = Pen::basic(&data[1..])?;
                p.buttons &= 1;
                p.eraser = data[2] & 8 != 0;
                Some(Report::Pen(p))
            }
            (BambooPad, 0x10) if flags == 6 => {
                let button = *data.get(23)?;
                Some(aux(if button <= 2 { button } else { 0 }, 0))
            }
            (Pl, _) => self.pl(data),
            (Ptu, _) => {
                let mut p = Pen::basic(data)?;
                p.buttons = u32::from(((flags >> 1) & 1) | ((flags >> 3) & 2));
                p.eraser = flags & 4 != 0;
                Some(Report::Pen(p))
            }
            _ => None,
        }
    }

    fn legacy_tool(&mut self, data: &[u8]) -> Option<Report> {
        let d = data.first_chunk::<10>()?;
        let flags = d[1];
        let third_gen = matches!(self.kind, I3 | I3Extra);
        if !third_gen && d[0] == 0x10 && flags == 0x20 {
            return None;
        }
        if flags == 0x80 {
            return Some(Report::Out);
        }
        if flags == 0xc2 && (!third_gen || d[0] == 2) {
            self.state.eraser = d[3] & 0x80 != 0;
            self.state.previous_pen = None;
            return None;
        }
        let rotation = if third_gen {
            if d[0] == 2 && !matches!(flags & 0xf0, 0xe0 | 0xa0) {
                return None;
            }
            d[0] == 2 && matches!(flags, 0xea | 0xaa)
        } else {
            if self.kind == I4 && matches!(flags, 0xec | 0xac) {
                return None;
            }
            if flags & 0x20 == 0 && flags & 0x0a != 0x0a {
                return None;
            }
            flags & 0x0a == 0x0a
        };
        // Rotation frames have coordinates, but no pressure or side-switch bits.
        let mut p = if rotation {
            self.state.previous_pen?
        } else {
            Pen {
                pressure: (u32::from(d[6]) << 3) | u32::from(((d[7] & 0xc0) >> 5) | (flags & 1)),
                buttons: u32::from((flags >> 1) & 3),
                tilt: Some((
                    i32::from(((d[7] << 1) & 0x7e) | (d[8] >> 7)) - 64,
                    i32::from(d[8] & 0x7f) - 64,
                )),
                eraser: self.state.eraser,
                ..Pen::default()
            }
        };
        p.x = (le(d[3], d[2]) << 1) | u32::from((d[9] >> 1) & 1);
        p.y = (le(d[5], d[4]) << 1) | u32::from(d[9] & 1);
        self.state.previous_pen = Some(p);
        Some(Report::Pen(p))
    }

    fn bamboo(&mut self, data: &[u8]) -> Option<Report> {
        let d = data.first_chunk::<8>()?;
        let mut p = Pen::basic(d)?;
        p.pressure &= 0x3ff;
        let pen = d[1] & 0x80 != 0 || p.x | p.y | p.pressure != 0;
        if pen && d[1] & 0x40 != 0 {
            return None;
        }
        let buttons = if self.kind == Bamboo {
            if let Some(&v) = data.get(8) {
                p.wheel = self.state.ring_steps(v)?;
            }
            (d[7] >> 3) & 15
        } else {
            d[7] >> 6
        };
        if !pen {
            return Some(aux(buttons, p.wheel));
        }
        p.aux = Some(u64::from(buttons));
        if d[1] & 1 == 0 {
            p.pressure = 0;
        }
        p.eraser = d[1] & 0x20 != 0;
        p.buttons &= 3;
        Some(Report::Pen(p))
    }

    fn pl(&mut self, data: &[u8]) -> Option<Report> {
        let d = data.first_chunk::<8>()?;
        if d[1] & 0x40 == 0 {
            return Some(Report::Out);
        }
        let eraser_switch = d[4] & 0x20 != 0;
        if self.state.previous_pen.is_none() {
            self.state.eraser = eraser_switch;
        }
        let coord =
            |a: u8, b: u8, c: u8| (u32::from(a & 3) << 14) + (u32::from(b) << 7) + u32::from(c);
        let p = Pen {
            x: coord(d[1], d[2], d[3]),
            y: coord(d[4], d[5], d[6]),
            pressure: (u32::from(d[7] ^ 0x40) << 2)
                | u32::from(((d[4] & 0x40) >> 5) | ((d[4] & 4) >> 2)),
            buttons: u32::from((d[4] >> 4) & 1)
                | (u32::from(eraser_switch && !self.state.eraser) << 1),
            eraser: eraser_switch && self.state.eraser,
            ..Pen::default()
        };
        self.state.previous_pen = Some(p);
        Some(Report::Pen(p))
    }
}

impl State {
    fn ring_steps(&mut self, raw: u8) -> Option<i32> {
        self.delta((raw & 0x80 != 0).then_some(raw & 0x7f), 72)
    }
    fn ring_aux(&mut self, keys: u8, switch: u8, ring: u8) -> Option<Report> {
        Some(aux(le(keys, switch & 1), self.ring_steps(ring)?))
    }
}
