use crate::{
    Result,
    config::{Profile, Rect, binding},
    error,
    pipeline::Point,
};
use std::sync::Mutex;
use tabbi_protocols::Pen;
use windows_sys::Win32::{
    Foundation::{FreeLibrary, HMODULE, POINT},
    System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW},
    UI::{
        Controls::*,
        Input::{KeyboardAndMouse::*, Pointer::*},
        WindowsAndMessaging::*,
    },
};

use crate::platform::send;
fn mouse(dx: i32, dy: i32, flags: u32, data: u32) -> Result<()> {
    send(INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx,
                dy,
                mouseData: data,
                dwFlags: flags,
                ..Default::default()
            },
        },
    })
}
fn press(k: u16, down: bool) -> Result<()> {
    let (a, b, data) = match k {
        1 => (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, 0),
        2 => (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, 0),
        3 => (MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, 0),
        4 | 5 => (MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, (k - 3) as u32),
        _ => {
            return send(INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: k,
                        dwFlags: if down { 0 } else { KEYEVENTF_KEYUP },
                        ..Default::default()
                    },
                },
            });
        }
    };
    mouse(0, 0, if down { a } else { b }, data)
}
// Shared pen/pad bindings need ordered OS transitions. A count alone can
// send a stale release after another reader has already pressed the key.
static HOLDERS: [Mutex<u32>; 256] = [const { Mutex::new(0) }; 256];
fn transition(
    holders: &Mutex<u32>,
    down: bool,
    mut send: impl FnMut() -> Result<()>,
) -> Result<()> {
    let mut count = holders.lock().unwrap_or_else(|e| e.into_inner());
    if down {
        if *count == 0 {
            send()?;
        }
        *count += 1;
    } else {
        *count = count.checked_sub(1).ok_or("Unbalanced release")?;
        if *count == 0 {
            // A failed single-event SendInput inserted nothing. Retry only the
            // last release, under the same lock, before a new holder can press.
            send().or_else(|_| send())?;
        }
    }
    Ok(())
}

// A float-to-integer cast truncates positive values. Negative results
// map to zero in either case. Keep pixel rounding before normalization.
fn pixel(x: f64, origin: f64, len: f64) -> i32 {
    // Keep ties away from zero without relying on the CRT rounding path.
    // Subtracting the integral part also preserves values one ULP below a tie.
    let integer = f64::from(x as i32);
    let delta = x - integer;
    let nearest = integer + f64::from(i32::from(delta >= 0.5) - i32::from(delta <= -0.5));
    (((nearest - origin + 0.5) * 65536. / len) as i32).clamp(0, 65535)
}
pub struct Output {
    desktop: Rect,
    relative: bool,
    barrel: bool,
    frac: (f64, f64),
    ink: Option<Ink>,
    bindings: Vec<u16>,
    held: [bool; 97],
    aux: u64,
    pen: u32,
    tip: bool,
    wheel_enabled: bool,
}
impl Output {
    pub fn new(p: &Profile, desktop: Rect, aux: bool) -> Result<Self> {
        let ink = if p.mode == "ink" && !aux {
            Some(Ink::new()?)
        } else {
            None
        };
        let mut bindings = vec![0; 97];
        bindings[0] = binding(&p.tip).unwrap_or_default();
        for (i, key) in p.buttons.iter().enumerate() {
            bindings[1 + i] = binding(key).unwrap_or_default()
        }
        for (i, key) in p.aux.iter().enumerate() {
            bindings[33 + i] = binding(key).unwrap_or_default()
        }
        if ink.is_some() {
            if bindings[0] == 1 {
                bindings[0] = 0
            }
            if bindings[1] == 2 {
                bindings[1] = 0
            }
        }
        Ok(Self {
            desktop,
            barrel: p.buttons.first().is_some_and(|s| s == "right"),
            relative: p.mode == "relative",
            frac: (0., 0.),
            ink,
            bindings,
            held: [false; 97],
            aux: 0,
            pen: 0,
            tip: false,
            wheel_enabled: p.wheel,
        })
    }
    fn switch(&mut self, i: usize, down: bool) -> Result<()> {
        let key = self.bindings[i];
        if key == 0 || self.held[i] == down {
            return Ok(());
        }
        let result = transition(&HOLDERS[key as usize], down, || press(key, down));
        self.held[i] = down && result.is_ok();
        result
    }
    pub fn aux(&mut self, buttons: u64, wheel: i32) -> Result<()> {
        let mut mask = self.aux ^ buttons;
        while mask != 0 {
            let i = mask.trailing_zeros();
            self.switch(33 + i as usize, buttons & (1 << i) != 0)?;
            mask &= mask - 1
        }
        self.aux = buttons;
        if wheel != 0 && self.wheel_enabled {
            mouse(0, 0, MOUSEEVENTF_WHEEL, (wheel.clamp(-16, 16) * 120) as u32)?
        }
        Ok(())
    }
    pub fn pen(&mut self, p: Pen, pt: Point) -> Result<()> {
        let d = self.desktop;
        if let Some(ink) = &mut self.ink {
            ink.update(pt, p, self.barrel && p.buttons & 1 != 0)?
        } else if self.relative {
            let x = pt.x + self.frac.0;
            let y = pt.y + self.frac.1;
            self.frac = (x - x.round(), y - y.round());
            if x.round() != 0. || y.round() != 0. {
                mouse(x.round() as i32, y.round() as i32, MOUSEEVENTF_MOVE, 0)?
            }
        } else {
            mouse(
                pixel(pt.x, d.x, d.w),
                pixel(pt.y, d.y, d.h),
                MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK,
                0,
            )?
        }
        if self.tip != pt.contact {
            self.switch(0, pt.contact)?;
            self.tip = pt.contact
        }
        let mut mask = self.pen ^ p.buttons;
        while mask != 0 {
            let i = mask.trailing_zeros();
            self.switch(1 + i as usize, p.buttons & (1 << i) != 0)?;
            mask &= mask - 1
        }
        self.pen = p.buttons;
        if p.aux.is_some() || p.wheel != 0 {
            self.aux(p.aux.unwrap_or(self.aux), p.wheel)?
        }
        Ok(())
    }
    pub fn out(&mut self) -> Result<()> {
        self.frac = (0., 0.);
        self.pen = 0;
        self.tip = false;
        for i in 0..33 {
            self.switch(i, false)?
        }
        if let Some(ink) = &mut self.ink {
            ink.exit()?
        }
        Ok(())
    }
}
impl Drop for Output {
    fn drop(&mut self) {
        for i in 0..97 {
            let _ = self.switch(i, false);
        }
    }
}
type Create = unsafe extern "system" fn(i32, u32, i32) -> HSYNTHETICPOINTERDEVICE;
type Inject =
    unsafe extern "system" fn(HSYNTHETICPOINTERDEVICE, *const POINTER_TYPE_INFO, u32) -> i32;
type Destroy = unsafe extern "system" fn(HSYNTHETICPOINTERDEVICE);
struct User32(HMODULE);
impl Drop for User32 {
    fn drop(&mut self) {
        // SAFETY: this wrapper owns one LoadLibraryEx reference.
        unsafe {
            FreeLibrary(self.0);
        }
    }
}
struct Ink {
    _module: User32,
    h: HSYNTHETICPOINTERDEVICE,
    inject: Inject,
    destroy: Destroy,
    last: Option<POINTER_PEN_INFO>,
    contact: bool,
}
impl Ink {
    fn new() -> Result<Self> {
        // SAFETY: resolve the exact WinUser ABI dynamically so earlier Win10 versions
        // can load mouse mode. retain a System32 module reference until after device destruction.
        unsafe {
            let user = LoadLibraryExW(
                windows_sys::w!("user32.dll"),
                std::ptr::null_mut(),
                LOAD_LIBRARY_SEARCH_SYSTEM32,
            );
            if user.is_null() {
                return Err(error());
            }
            let module = User32(user);
            let get = |s: &std::ffi::CStr| {
                GetProcAddress(user, s.as_ptr().cast())
                    .ok_or("Windows Ink requires Windows 10 1809+".to_string())
            };
            let create: Create = std::mem::transmute(get(c"CreateSyntheticPointerDevice")?);
            let inject: Inject = std::mem::transmute(get(c"InjectSyntheticPointerInput")?);
            let destroy: Destroy = std::mem::transmute(get(c"DestroySyntheticPointerDevice")?);
            let h = create(PT_PEN, 1, POINTER_FEEDBACK_NONE);
            if h.is_null() {
                return Err(error());
            }
            Ok(Self {
                _module: module,
                h,
                inject,
                destroy,
                last: None,
                contact: false,
            })
        }
    }
    fn emit(&self, pen: POINTER_PEN_INFO) -> Result<()> {
        let data = POINTER_TYPE_INFO {
            r#type: PT_PEN,
            Anonymous: POINTER_TYPE_INFO_0 { penInfo: pen },
        };
        // SAFETY: this live synthetic device accepts one PT_PEN union per invocation.
        if unsafe { (self.inject)(self.h, &data, 1) } == 0 {
            Err(format!("Windows Ink: {}", error()))
        } else {
            Ok(())
        }
    }
    fn update(&mut self, pt: Point, p: Pen, barrel: bool) -> Result<()> {
        let mut pen = POINTER_PEN_INFO::default();
        let info = &mut pen.pointerInfo;
        info.pointerType = PT_PEN;
        info.pointerId = 1;
        info.ptPixelLocation = POINT {
            x: pt.x.round() as i32,
            y: pt.y.round() as i32,
        };
        info.pointerFlags = flags(self.contact, pt.contact);
        if p.eraser {
            pen.penFlags = PEN_FLAG_INVERTED | PEN_FLAG_ERASER
        }
        if barrel {
            pen.penFlags |= PEN_FLAG_BARREL;
            info.pointerFlags |= POINTER_FLAG_SECONDBUTTON
        }
        pen.penMask = PEN_MASK_PRESSURE;
        if pt.contact {
            pen.pressure = ((pt.pressure * 1024.).round() as u32).clamp(1, 1024)
        }
        if let Some((x, y)) = p.tilt {
            pen.penMask |= PEN_MASK_TILT_X | PEN_MASK_TILT_Y;
            pen.tiltX = x.clamp(-90, 90);
            pen.tiltY = y.clamp(-90, 90)
        }
        self.emit(pen)?;
        self.last = Some(pen);
        self.contact = pt.contact;
        Ok(())
    }
    fn exit(&mut self) -> Result<()> {
        if let Some(mut p) = self.last {
            p.pressure = 0;
            p.penFlags = 0;
            if self.contact {
                p.pointerInfo.pointerFlags = flags(true, false);
                self.emit(p)?;
                self.contact = false
            }
            p.pointerInfo.pointerFlags = POINTER_FLAG_UPDATE;
            self.emit(p)?;
            self.last = None;
        }
        Ok(())
    }
}
fn flags(old: bool, down: bool) -> u32 {
    let event = match (old, down) {
        (false, true) => POINTER_FLAG_DOWN,
        (true, false) => POINTER_FLAG_UP,
        _ => POINTER_FLAG_UPDATE,
    };
    event
        | POINTER_FLAG_INRANGE
        | if down {
            POINTER_FLAG_INCONTACT | POINTER_FLAG_FIRSTBUTTON
        } else {
            0
        }
}
impl Drop for Ink {
    fn drop(&mut self) {
        let _ = self.exit();
        // SAFETY: single owner. No more injection calls after this point.
        unsafe { (self.destroy)(self.h) }
    }
}
#[test]
fn shared_bindings_keep_transitions_and_failures_ordered() {
    let n = Mutex::new(0);
    assert!(transition(&n, true, || Err("blocked".into())).is_err());
    let mut events = vec![];
    for down in [true, true, false, false, true, false] {
        transition(&n, down, || {
            assert!(n.try_lock().is_err());
            events.push(down);
            Ok(())
        })
        .unwrap();
    }
    assert_eq!(events, [true, false, true, false]);
    transition(&n, true, || Ok(())).unwrap();
    let mut attempts = 0;
    transition(&n, false, || {
        attempts += 1;
        if attempts == 1 {
            Err("busy".into())
        } else {
            Ok(())
        }
    })
    .unwrap();
    assert_eq!(attempts, 2);
    assert!(transition(&n, false, || panic!("unbalanced release")).is_err());
    assert_eq!(*n.lock().unwrap(), 0);
}
#[test]
fn absolute_normalization_matches_floor_at_pixel_boundaries() {
    for (origin, len) in [
        (-3840., 3840),
        (-1920., 4480),
        (0., 1366),
        (1024., 2560),
        (0., 1),
    ] {
        for i in -2..=len + 2 {
            for sub in [-0.50001, -0.5, -0.49999, 0., 0.49999, 0.5, 0.50001] {
                let x: f64 = origin + f64::from(i) + sub;
                for x in [x.next_down(), x, x.next_up()] {
                    let old = (((x.round() - origin + 0.5) * 65536. / f64::from(len)).floor()
                        as i32)
                        .clamp(0, 65535);
                    assert_eq!(pixel(x, origin, len as f64), old);
                }
            }
        }
    }
}
#[test]
fn ink_sequence() {
    assert_ne!(flags(false, true) & POINTER_FLAG_DOWN, 0);
    assert_ne!(flags(true, true) & POINTER_FLAG_UPDATE, 0);
    assert_ne!(flags(true, false) & POINTER_FLAG_UP, 0);
    assert_eq!(flags(false, false) & POINTER_FLAG_INCONTACT, 0)
}

#[test]
#[ignore = "requires an interactive Windows 10 1809+ session"]
fn ink_open_close_without_input() {
    drop(Ink::new().expect("CreateSyntheticPointerDevice(PT_PEN)"));
}
