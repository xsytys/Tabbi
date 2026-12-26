//! Allocation-free report decoders for Tabbi. Keep one parser per HID collection.
//! Layouts ported from OpenTabletDriver v0.6.8.1 (LGPL-3.0-or-later). See docs/PROTOCOLS.md.
#![forbid(unsafe_code)]

pub mod extended;
mod other;
mod uc_logic;
mod wacom;
mod xp_pen;

#[cfg(test)]
mod tests;

/// Device-native coordinates and pressure. Button zero is the first side switch.
/// `aux == None` means the frame does not contain a pad button snapshot.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Pen {
    pub x: u32,
    pub y: u32,
    pub pressure: u32,
    pub tilt: Option<(i32, i32)>,
    pub buttons: u32,
    pub eraser: bool,
    pub aux: Option<u64>,
    pub wheel: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Report {
    Pen(Pen),
    Aux { buttons: u64, wheel: i32 },
    Out,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Tablet,
    TiltTablet,
    Aux,
    Xp,
    XpOffsetAux,
    XpPressure,
    XpGen2,
    XpDedicated,
    XpDeco,
    Xence,
    Uc,
    UcTilt,
    UcV1,
    UcV2,
    Giano,
    Kamvas,
    Huion,
    Inspiroy,
    Intuos,
    V1,
    V2,
    V3,
    I3,
    I3Extra,
    I4,
    Pro,
    Cintiq,
    Wacom64,
    Bamboo,
    BambooPad,
    BambooV2,
    Graphire,
    Pl,
    Ptu,
    Veikk,
    VeikkTilt,
    VeikkA15,
    VeikkV1,
    Genius,
    GeniusV2,
    Lifetec,
    Silvercrest,
    Bosto,
    WoodPad,
    Fma,
    RobotPen,
    Acepen,
    Xenx,
    TenMoon,
}

// A full name must match the expected namespace. Never dynamically load code by name.
macro_rules! registry {
    ($($kind:ident, $skip:literal, $path:literal;)+) => {
        const REGISTRY: &[(&str, Kind, usize)] = &[
            $((concat!("OpenTabletDriver.", $path), Kind::$kind, $skip),)+
        ];
    }
}

registry! {
    Tablet, 0, "Plugin.Tablet.TabletReportParser";
    TiltTablet, 0, "Plugin.Tablet.TiltTabletReportParser";
    Aux, 0, "Plugin.Tablet.AuxReportParser";
    Tablet, 1, "Configurations.Parsers.SkipByteTabletReportParser";
    Xp, 0, "Configurations.Parsers.XP_Pen.XP_PenReportParser";
    XpOffsetAux, 0, "Configurations.Parsers.XP_Pen.XP_PenOffsetAuxReportParser";
    XpPressure, 0, "Configurations.Parsers.XP_Pen.XP_PenOffsetPressureReportParser";
    XpGen2, 0, "Configurations.Parsers.XP_Pen.XP_PenGen2ReportParser";
    XpDedicated, 0, "Configurations.Parsers.XP_Pen.XP_PenDedicatedAuxReportParser";
    XpDeco, 0, "Configurations.Parsers.XP_Pen.XP_PenDeco03ReportParser";
    Xence, 0, "Configurations.Parsers.XenceLabs.XenceLabsReportParser";
    Uc, 0, "Configurations.Parsers.UCLogic.UCLogicReportParser";
    UcTilt, 0, "Configurations.Parsers.UCLogic.UCLogicTiltReportParser";
    UcV1, 0, "Configurations.Parsers.UCLogic.UCLogicV1ReportParser";
    UcV2, 0, "Configurations.Parsers.UCLogic.UCLogicV2ReportParser";
    Giano, 0, "Configurations.Parsers.Huion.GianoReportParser";
    Kamvas, 0, "Configurations.Parsers.Huion.KamvasOffsetReportParser";
    Huion, 0, "Configurations.Parsers.Huion.HuionTiltReportParser";
    Inspiroy, 0, "Configurations.Parsers.Huion.InspiroyReportParser";
    Intuos, 0, "Configurations.Parsers.Wacom.Intuos.IntuosReportParser";
    Intuos, 1, "Configurations.Parsers.Wacom.Intuos.WacomDriverIntuosReportParser";
    V1, 0, "Configurations.Parsers.Wacom.IntuosV1.IntuosV1ReportParser";
    V1, 1, "Configurations.Parsers.Wacom.IntuosV1.WacomDriverIntuosV1ReportParser";
    V2, 0, "Configurations.Parsers.Wacom.IntuosV2.IntuosV2ReportParser";
    V2, 1, "Configurations.Parsers.Wacom.IntuosV2.WacomDriverIntuosV2ReportParser";
    V3, 0, "Configurations.Parsers.Wacom.IntuosV3.IntuosV3ReportParser";
    V3, 1, "Configurations.Parsers.Wacom.IntuosV3.WacomDriverIntuosV3ReportParser";
    I3, 0, "Configurations.Parsers.Wacom.Intuos3.Intuos3ReportParser";
    I3, 1, "Configurations.Parsers.Wacom.Intuos3.WacomDriverIntuos3ReportParser";
    I3Extra, 0, "Configurations.Parsers.Wacom.Intuos3.Intuos3ExtraAuxReportParser";
    I4, 0, "Configurations.Parsers.Wacom.Intuos4.Intuos4ReportParser";
    I4, 1, "Configurations.Parsers.Wacom.Intuos4.WacomDriverIntuos4ReportParser";
    Pro, 0, "Configurations.Parsers.Wacom.IntuosPro.IntuosProReportParser";
    Pro, 1, "Configurations.Parsers.Wacom.IntuosPro.WacomDriverIntuosProReportParser";
    Cintiq, 0, "Configurations.Parsers.Wacom.CintiqV1.CintiqV1ReportParser";
    Wacom64, 0, "Configurations.Parsers.Wacom.Wacom64bAuxReportParser";
    Bamboo, 0, "Configurations.Parsers.Wacom.Bamboo.BambooReportParser";
    BambooPad, 0, "Configurations.Parsers.Wacom.BambooPad.BambooPadReportParser";
    BambooV2, 0, "Configurations.Parsers.Wacom.BambooV2.BambooV2AuxReportParser";
    Graphire, 0, "Configurations.Parsers.Wacom.Graphire.GraphireReportParser";
    Pl, 0, "Configurations.Parsers.Wacom.PL.PLReportParser";
    Ptu, 0, "Configurations.Parsers.Wacom.PTU.PTUReportParser";
    Veikk, 0, "Configurations.Parsers.Veikk.VeikkReportParser";
    VeikkTilt, 0, "Configurations.Parsers.Veikk.VeikkTiltReportParser";
    VeikkA15, 0, "Configurations.Parsers.Veikk.VeikkA15ReportParser";
    VeikkV1, 0, "Configurations.Parsers.Veikk.VeikkV1ReportParser";
    Genius, 0, "Configurations.Parsers.Genius.GeniusReportParser";
    GeniusV2, 0, "Configurations.Parsers.Genius.GeniusReportParserV2";
    Lifetec, 0, "Configurations.Parsers.Lifetec.LifetecReportParser";
    Silvercrest, 0, "Configurations.Parsers.Silvercrest.SilvercrestReportParser";
    Bosto, 0, "Configurations.Parsers.Bosto.BostoReportParser";
    WoodPad, 0, "Configurations.Parsers.ViewSonic.WoodPadReportParser";
    Fma, 0, "Configurations.Parsers.FlooGoo.FmaReportParser";
    RobotPen, 0, "Configurations.Parsers.RobotPen.RobotPenReportParser";
    Acepen, 0, "Configurations.Parsers.Acepen.AcepenReportParser";
    Xenx, 0, "Configurations.Parsers.XENX.XENXReportParser";
    TenMoon, 0, "Configurations.Parsers.TenMoon.TenMoonReportParser";
}

#[derive(Debug, Clone)]
pub struct Parser {
    kind: Kind,
    skip: usize,
    state: State,
}

#[derive(Default, Debug, Clone)]
struct State {
    buttons: u64,
    ring: Option<u8>,
    deco_wheel: u8,
    previous_pen: Option<Pen>,
    eraser: bool,
}

impl Parser {
    /// Resolve a fully qualified OTD parser name or its short class name.
    pub fn new(name: &str) -> Option<Self> {
        let short = !name.contains('.');
        let &(_, kind, skip) = REGISTRY.iter().find(|(full, _, _)| {
            if short {
                full.rsplit('.').next() == Some(name)
            } else {
                *full == name
            }
        })?;
        Some(Self {
            kind,
            skip,
            state: State::default(),
        })
    }

    pub fn names() -> impl ExactSizeIterator<Item = &'static str> {
        REGISTRY.iter().map(|(name, _, _)| *name)
    }

    /// Input includes the HID report ID. The reader should separately check the
    /// configured frame length because older models share short packet layouts.
    /// No output on truncation of required fields or unhandled report types.
    pub fn parse(&mut self, data: &[u8]) -> Option<Report> {
        use Kind::*;
        let d = data.get(self.skip..)?;
        let report = match self.kind {
            Tablet => Report::Pen(Pen::basic(d)?),
            TiltTablet => Report::Pen(Pen::tilted(d)?),
            Aux => aux(*d.get(3)? & 15, 0),
            Xp | XpOffsetAux | XpPressure | XpGen2 | XpDedicated | XpDeco | Xence => self.xp(d)?,
            Uc | UcTilt | UcV1 | UcV2 | Giano | Kamvas | Huion | Inspiroy => self.uc(d)?,
            Intuos | V1 | V2 | V3 | I3 | I3Extra | I4 | Pro | Cintiq | Wacom64 | Bamboo
            | BambooPad | BambooV2 | Graphire | Pl | Ptu => self.wacom(d)?,
            Veikk | VeikkTilt | VeikkA15 | VeikkV1 => self.veikk(d)?,
            Genius | GeniusV2 | Lifetec | Silvercrest | Bosto | WoodPad | Fma | RobotPen
            | Acepen | Xenx | TenMoon => self.other(d)?,
        };
        match report {
            Report::Aux { buttons, .. } => self.state.buttons = buttons,
            Report::Out => {
                self.state.previous_pen = None;
                self.state.eraser = false;
            }
            _ => {}
        }
        Some(report)
    }
}

impl State {
    fn wheel_only(&self, wheel: i32) -> Report {
        aux(self.buttons, wheel)
    }

    /// Convert absolute ring positions to shortest signed steps across wraparound.
    fn delta(&mut self, position: Option<u8>, period: u8) -> Option<i32> {
        if position.is_some_and(|p| p >= period) {
            return None;
        }
        let old = std::mem::replace(&mut self.ring, position);
        let (Some(a), Some(b)) = (old, position) else {
            return Some(0);
        };
        let period = i32::from(period);
        let delta = i32::from(b) - i32::from(a);
        Some(if delta.abs() > period / 2 {
            delta - delta.signum() * period
        } else {
            delta
        })
    }
}

fn aux(buttons: impl Into<u64>, wheel: i32) -> Report {
    Report::Aux {
        buttons: buttons.into(),
        wheel,
    }
}

fn signed(b: u8) -> i32 {
    i32::from(b as i8)
}
fn le(lo: u8, hi: u8) -> u32 {
    u32::from(u16::from_le_bytes([lo, hi]))
}
fn signed16(lo: u8, hi: u8) -> i32 {
    i32::from(i16::from_le_bytes([lo, hi]))
}
fn triple(lo: u8, mid: u8, hi: u8) -> u32 {
    le(lo, mid) | (u32::from(hi) << 16)
}
fn buttons20(d: &[u8]) -> Option<u32> {
    let &[a, b, c] = d.first_chunk()?;
    Some(triple(a, b, c & 15))
}

impl Pen {
    fn basic(d: &[u8]) -> Option<Self> {
        let &[_, flags, x1, x2, y1, y2, p1, p2] = d.first_chunk()?;
        Some(Self {
            x: le(x1, x2),
            y: le(y1, y2),
            pressure: le(p1, p2),
            buttons: u32::from((flags >> 1) & 7),
            ..Self::default()
        })
    }

    fn tilted(d: &[u8]) -> Option<Self> {
        let d = d.first_chunk::<12>()?;
        Some(Self {
            tilt: Some((signed(d[10]), signed(d[11]))),
            ..Self::basic(d)?
        })
    }

    fn wide(d: &[u8]) -> Option<Self> {
        let &[_, flags, x1, x2, x3, y1, y2, y3, p1, p2] = d.first_chunk()?;
        Some(Self {
            x: triple(x1, x2, x3),
            y: triple(y1, y2, y3),
            pressure: le(p1, p2),
            buttons: u32::from((flags >> 1) & 3),
            ..Self::default()
        })
    }
}
