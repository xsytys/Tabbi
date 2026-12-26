//! Optional decoding of additional channels for diagnostics and advanced clients.
//! The regular [Parser] keeps no touch buffer and does not invoke this module.
use super::{Kind::*, Parser, Report, le, signed, signed16};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mouse {
    pub x: u32,
    pub y: u32,
    pub buttons: u8,
    pub scroll: i32,
    pub aux: Option<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tool {
    pub serial: u32,
    pub id: u32,
    pub eraser: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Proximity {
    pub near: bool,
    pub distance: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ring {
    pub position: Option<u8>,
    pub pressed: bool,
}

/// Touch array indices are stable contact IDs, up to 16 simultaneous contacts.
pub type Contacts = [Option<(u32, u32)>; 16];

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtendedReport<'a> {
    pub primary: Option<Report>,
    pub contacts: Option<&'a Contacts>,
    pub mouse: Option<Mouse>,
    pub tool: Option<Tool>,
    pub proximity: Option<Proximity>,
    /// Device-native angular units, not normalized degrees.
    pub rotation: Option<i32>,
    pub ring: Option<Ring>,
    pub second_wheel: Option<i32>,
}

#[derive(Debug, Clone)]
pub struct ExtendedParser {
    parser: Parser,
    contacts: Contacts,
    rotation: i32,
}

impl ExtendedParser {
    pub fn new(name: &str) -> Option<Self> {
        Some(Self {
            parser: Parser::new(name)?,
            contacts: [None; 16],
            rotation: 0,
        })
    }

    /// Only actual distance channels, never proximity-only placeholder values.
    pub fn distance(&mut self, data: &[u8]) -> Option<u8> {
        let capable = !matches!(self.parser.kind, Ptu | Bamboo | Graphire);
        let prox = self.parse(data)?.proximity?;
        (capable && prox.near).then_some(prox.distance)
    }
    /// The returned contacts borrow this parser until the next sample.
    pub fn parse(&mut self, data: &[u8]) -> Option<ExtendedReport<'_>> {
        let d = data.get(self.parser.skip..)?;
        let &[id, f] = d.first_chunk()?;
        let kind = self.parser.kind;
        let primary = self.parser.parse(data);
        let pen = matches!(primary, Some(Report::Pen(_)));
        let aux = matches!(primary, Some(Report::Aux { .. }));
        let mut r = ExtendedReport {
            primary,
            ..Default::default()
        };
        let prox = |near, distance| Some(Proximity { near, distance });
        let ring = |pressed| {
            Some(Ring {
                position: self.parser.state.ring,
                pressed,
            })
        };
        match (kind, id) {
            (Wacom64, _) | (V2, 0x21 | 0xd2) => {
                update_contacts(&mut self.contacts, d, kind == V2)?;
                r.contacts = Some(&self.contacts);
            }
            (Intuos, 2) if pen => {
                if let Some(&v) = d.get(8) {
                    r.proximity = prox(f & 0x80 != 0, v)
                }
            }
            (Ptu, _) if pen => r.proximity = prox(f & 0x20 != 0, 0),
            (V2, 0x10) if pen => {
                if let Some(t) = d.first_chunk::<17>() {
                    r.proximity = prox(f & 0x20 != 0, t[16]);
                    r.rotation = Some(signed16(t[12], t[13]));
                }
            }
            (V2, 0x1e) if pen => r.proximity = prox(f & 0x20 != 0, *d.get(11)?),
            (V3, 0x1e) if pen => {
                if let Some(t) = d.first_chunk::<20>() {
                    r.proximity = prox(t[2] & 0x40 != 0, t[19]);
                    r.rotation = Some(signed16(t[15], t[16]));
                }
            }
            (V3, 0x1f) if pen => {
                if let Some(t) = d.first_chunk::<14>() {
                    r.proximity = prox(t[2] & 0x40 != 0, t[13])
                }
            }
            (V1 | I3 | I3Extra | I4 | Pro | Cintiq, 2 | 0x10) => {
                let d = d.first_chunk::<10>()?;
                let third = matches!(kind, I3 | I3Extra);
                let near = f & 0x40 != 0;
                if f == 0xc2 && !pen {
                    self.rotation = 0;
                    r.tool = Some(Tool {
                        serial: (u32::from(d[3] & 15) << 28)
                            | (u32::from(d[4]) << 20)
                            | (u32::from(d[5]) << 12)
                            | (u32::from(d[6]) << 4)
                            | u32::from(d[7] >> 4),
                        id: (u32::from(d[2]) << 4)
                            | u32::from(d[3] >> 4)
                            | (u32::from(d[7] & 15) << 20)
                            | (u32::from(d[8] & 0xf0) << 8),
                        eraser: d[3] & 128 != 0,
                    });
                    r.proximity = prox(near, d[9] >> 2);
                } else if id == 2
                    && ((third && matches!(f & 0xf0, 0xb0 | 0xf0))
                        || (kind == I4 && matches!(f, 0xac | 0xec)))
                {
                    let bits = if third { d[8] >> 2 } else { d[6] };
                    let wheel = if third {
                        d[8] & 3
                    } else {
                        d[7].reverse_bits() & 3
                    };
                    r.mouse = Some(Mouse {
                        x: (le(d[3], d[2]) << 1) | u32::from((d[9] >> 1) & 1),
                        y: (le(d[5], d[4]) << 1) | u32::from(d[9] & 1),
                        buttons: (bits & 0x19) | ((bits & 2) << 1) | ((bits & 4) >> 1),
                        scroll: match wheel {
                            1 | 3 => 1,
                            2 => -1,
                            _ => 0,
                        },
                        aux: None,
                    });
                    r.proximity = prox(near, if third { d[9] } else { d[9] >> 2 });
                } else if pen {
                    let rotation = if third {
                        id == 2 && matches!(f, 0xea | 0xaa)
                    } else {
                        f & 0x0a == 0x0a
                    };
                    if rotation {
                        let angle = (i32::from(d[6]) << 2) | i32::from(d[7] >> 6);
                        self.rotation = if d[7] & 0x20 != 0 { angle } else { -angle };
                    }
                    r.rotation = Some(self.rotation);
                    r.proximity = prox(near, d[9]);
                } else if primary == Some(Report::Out) {
                    self.rotation = 0;
                }
            }
            (Bamboo | Graphire, 2) => {
                let t = d.first_chunk::<8>()?;
                if pen {
                    r.proximity = prox(f & 0x80 != 0, 0);
                }
                if primary.is_none() && f & 0x40 != 0 {
                    let delta = i32::from(t[7] & 1);
                    r.mouse = Some(Mouse {
                        x: le(t[2], t[3]),
                        y: le(t[4], t[5]),
                        buttons: f & 7,
                        scroll: if t[7] & 2 != 0 { -delta } else { delta },
                        aux: Some(if kind == Bamboo {
                            (t[7] >> 3) & 15
                        } else {
                            t[7] >> 6
                        }),
                    });
                } else if kind == Bamboo && t.len() < d.len() {
                    r.ring = ring(false)
                }
            }
            (Genius, 0x11) => {
                let t = d.first_chunk::<8>()?;
                r.mouse = Some(Mouse {
                    x: le(t[2], t[3]),
                    y: le(t[4], t[5]),
                    buttons: f & 7,
                    scroll: signed(t[6]),
                    aux: None,
                });
            }
            (Pro, 3) | (V2, 0x11) | (BambooV2, 2) if aux => r.ring = ring(d.get(3)? & 1 != 0),
            (I4, 0x0c) if aux => r.ring = ring(d.get(2)? & 1 != 0),
            (Huion, _) if f == 0xf0 && aux => r.ring = ring(false),
            (Huion, _) if f == 0xe0 && aux => {
                r.ring = Some(Ring {
                    position: None,
                    pressed: d.get(5)? & 16 != 0,
                })
            }
            (Silvercrest, 0x0a) if aux => {
                r.ring = Some(Ring {
                    position: None,
                    pressed: *d.get(3)? == 1,
                })
            }
            (Xp | XpGen2 | XpPressure | XpDedicated | XpOffsetAux | Xence, _) if aux => {
                r.second_wheel = Some(match d.get(7)? & 0x30 {
                    0x10 | 0x30 => 1,
                    0x20 => -1,
                    _ => 0,
                });
            }
            (Giano | Kamvas, _) if f == 0xf1 && d.len() >= 8 => {
                r.second_wheel = Some(if d[3] == 2 {
                    match d[5] {
                        1 => 1,
                        2 => -1,
                        _ => 0,
                    }
                } else {
                    0
                });
            }
            (Giano | Kamvas, _) if f == 0xf0 && aux => r.second_wheel = Some(signed(*d.get(6)?)),
            (V3, 0x11) if aux => r.second_wheel = Some(signed(d.get(5)? << 1) >> 1),
            _ => {}
        }
        (r != ExtendedReport::default()).then_some(r)
    }
}

fn update_contacts(state: &mut Contacts, d: &[u8], v2: bool) -> Option<()> {
    let &[_, count, id] = d.first_chunk()?;
    if !v2 && id == 0x81 {
        let mask = le(*d.get(3)?, *d.get(4)?);
        for (i, p) in state.iter_mut().enumerate() {
            if mask & (1 << i) == 0 {
                *p = None;
            }
        }
        return Some(());
    }
    let n = if v2 { 5 } else { usize::from(count) };
    // Validate the entire frame before changing any contact.
    let (chunks, _) = d.get(2..2 + n * 8)?.as_chunks::<8>();
    for t in chunks {
        let Some(index) = t[0].checked_sub(if v2 { 1 } else { 2 }) else {
            continue;
        };
        let Some(point) = state.get_mut(usize::from(index)) else {
            continue;
        };
        *point = if v2 {
            (t[1] != 0).then(|| (le(t[2], t[3]), le(t[4], t[5])))
        } else {
            (t[1] != 0x20).then(|| {
                (
                    (u32::from(t[2]) << 4) | u32::from(t[4] >> 4),
                    (u32::from(t[3]) << 4) | u32::from(t[4] & 15),
                )
            })
        };
    }
    Some(())
}
