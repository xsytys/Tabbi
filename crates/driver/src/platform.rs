use crate::{Result, config::Rect, error, pipeline::Monitor, wide};
use std::ptr::{null, null_mut};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::{Registry::*, Threading::*},
    UI::{HiDpi::*, WindowsAndMessaging::*},
};

pub fn dpi() {
    // SAFETY: called once before creating any windows on each process.
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}
pub fn monitors() -> Vec<Monitor> {
    unsafe extern "system" fn visit(h: HMONITOR, _: HDC, _: *mut RECT, arg: LPARAM) -> i32 {
        // SAFETY: EnumDisplayMonitors invokes synchronously while the Vec is alive.
        unsafe {
            let mut info = MONITORINFOEXW::default();
            info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
            if GetMonitorInfoW(h, &mut info.monitorInfo) != 0 {
                let r = info.monitorInfo.rcMonitor;
                let name = String::from_utf16_lossy(&info.szDevice)
                    .trim_end_matches('\0')
                    .to_owned();
                (*(arg as *mut Vec<Monitor>)).push(Monitor {
                    name,
                    primary: info.monitorInfo.dwFlags & 1 != 0,
                    rect: Rect {
                        x: r.left as f64,
                        y: r.top as f64,
                        w: (r.right - r.left) as f64,
                        h: (r.bottom - r.top) as f64,
                    },
                });
            }
        }
        1
    }
    let mut v = vec![];
    // SAFETY: only the callback accesses this exclusive reference during enumeration.
    unsafe {
        EnumDisplayMonitors(null_mut(), null(), Some(visit), &mut v as *mut _ as isize);
    }
    v
}
pub fn foreground() -> String {
    // SAFETY: process is opened only for its image name and closed exactly once.
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(GetForegroundWindow(), &mut pid);
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return String::new();
        }
        let mut name = [0u16; 1024];
        let mut len = name.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, name.as_mut_ptr(), &mut len);
        CloseHandle(h);
        if ok == 0 {
            return String::new();
        }
        String::from_utf16_lossy(&name[..len as usize])
            .rsplit('\\')
            .next()
            .unwrap_or_default()
            .into()
    }
}
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
pub fn startup(set: Option<bool>) -> Result<bool> {
    let path = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name("Tabbi.exe");
    let cmd = wide(&format!("\"{}\" --tray", path.display()));
    let key = wide(RUN);
    let name = wide("Tabbi");
    // SAFETY: strings are nul terminated. Registry writes require an explicit request.
    unsafe {
        if let Some(on) = set {
            let mut h = null_mut();
            let err = RegCreateKeyExW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                0,
                null(),
                0,
                KEY_SET_VALUE,
                null(),
                &mut h,
                null_mut(),
            );
            if err != 0 {
                return Err(std::io::Error::from_raw_os_error(err as i32).to_string());
            }
            let result = if on {
                RegSetValueExW(
                    h,
                    name.as_ptr(),
                    0,
                    REG_SZ,
                    cmd.as_ptr().cast(),
                    (cmd.len() * 2) as u32,
                )
            } else {
                RegDeleteValueW(h, name.as_ptr())
            };
            RegCloseKey(h);
            if result != 0 && result != ERROR_FILE_NOT_FOUND {
                return Err(std::io::Error::from_raw_os_error(result as i32).to_string());
            }
        }
        let mut data = vec![0u16; cmd.len() + 1];
        let mut bytes = (data.len() * 2) as u32;
        let ok = RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            data.as_mut_ptr().cast(),
            &mut bytes,
        );
        Ok(ok == 0 && data.get(..bytes as usize / 2) == Some(&cmd[..]))
    }
}
pub(crate) struct Handle(pub(crate) HANDLE);
impl Handle {
    pub fn new(raw: HANDLE) -> Result<Self> {
        if raw == INVALID_HANDLE_VALUE || raw.is_null() {
            Err(error())
        } else {
            Ok(Self(raw))
        }
    }
    pub fn event() -> Result<Self> {
        // SAFETY: unnamed manual reset event, owned by this wrapper.
        Self::new(unsafe { CreateEventW(null(), 1, 0, null()) })
    }
}
impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: private module wraps only valid uniquely owned handles.
        unsafe {
            CloseHandle(self.0);
        }
    }
}

use windows_sys::Win32::UI::Input::KeyboardAndMouse::{INPUT, SendInput};
pub(crate) fn send(input: INPUT) -> Result<()> {
    // SAFETY: exactly one initialized tagged INPUT, copied by the OS during SendInput.
    if unsafe { SendInput(1, &input, size_of::<INPUT>() as i32) } == 1 {
        Ok(())
    } else {
        Err(format!("SendInput: {}", error()))
    }
}

fn vendor(exe: &str) -> Option<&'static str> {
    match exe.to_ascii_lowercase().as_str() {
        "wacom_tablet.exe"
        | "wacom_tabletuser.exe"
        | "wtabletservicepro.exe"
        | "wtabletservicecon.exe"
        | "wacomtablet.exe" => Some("Wacom"),
        "huiontablet.exe"
        | "huiontabletcore.exe"
        | "huiontabletservice.exe"
        | "huionserver.exe" => Some("Huion"),
        "pentablet.exe"
        | "pentabletservice.exe"
        | "pentabletui.exe"
        | "xp-pen.exe"
        | "xppenwin.exe" => Some("XP-Pen"),
        "opentabletdriver.daemon.exe"
        | "opentabletdriver.ux.wpf.exe"
        | "opentabletdriver.ux.exe" => Some("OpenTabletDriver"),
        _ => None,
    }
}
pub fn conflicts() -> crate::Result<Vec<String>> {
    use windows_sys::Win32::System::Diagnostics::ToolHelp::*;
    // SAFETY: local snapshot only. Never open a process or read its memory.
    unsafe {
        let snapshot = Handle::new(CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0))?;
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut items = Vec::new();
        if Process32FirstW(snapshot.0, &mut entry) == 0 {
            return Err(error());
        }
        loop {
            let end = entry
                .szExeFile
                .iter()
                .position(|v| *v == 0)
                .unwrap_or(entry.szExeFile.len());
            if let Some(name) = vendor(&String::from_utf16_lossy(&entry.szExeFile[..end])) {
                items.push(name.to_string())
            }
            if Process32NextW(snapshot.0, &mut entry) == 0 {
                break;
            }
        }
        items.sort();
        items.dedup();
        Ok(items)
    }
}
#[test]
fn vendor_names_are_exact() {
    assert_eq!(vendor("Wacom_Tablet.exe"), Some("Wacom"));
    assert_eq!(vendor("huiontablet.EXE"), Some("Huion"));
    assert_eq!(
        vendor("OpenTabletDriver.Daemon.exe"),
        Some("OpenTabletDriver")
    );
    assert_eq!(vendor("PenTablet.exe"), Some("XP-Pen"));
    assert_eq!(vendor("NotPenTablet.exe"), None);
}
