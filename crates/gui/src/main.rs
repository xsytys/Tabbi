#![windows_subsystem = "windows"]
#![deny(unsafe_op_in_unsafe_fn)]
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    ptr::{null, null_mut},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
};
use tabbi::{ipc, platform, wide};
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
use windows::{
    Win32::System::Com::*,
    core::{PCWSTR, PWSTR},
};
use windows_sys::{
    Win32::{
        Foundation::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            HiDpi::*,
            Input::KeyboardAndMouse::{
                MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey,
            },
            Shell::*,
            WindowsAndMessaging::*,
        },
    },
    core::w,
};
type Res<T> = std::result::Result<T, Box<dyn std::error::Error>>;
static TASK_RUNNING: AtomicBool = AtomicBool::new(false);
static WATCH_RUNNING: AtomicBool = AtomicBool::new(false);
static SHUTTING_DOWN: AtomicBool = AtomicBool::new(false);
static RESTARTS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
fn deliver(tx: &mpsc::Sender<Value>, hwnd: usize, v: Value) {
    if tx.send(v).is_ok() {
        // SAFETY: integer notification without borrowed data.
        unsafe {
            PostMessageW(hwnd as HWND, RESPONSE, 0, 0);
        }
    }
}
fn background(tx: mpsc::Sender<Value>, hwnd: usize, q: Value) {
    if TASK_RUNNING.swap(true, Ordering::AcqRel) {
        deliver(
            &tx,
            hwnd,
            json!({"cmd":"service","op":q["op"],"ok":false,"error":"Busy"}),
        );
        return;
    }
    thread::spawn(move || {
        let op = q["op"].clone();
        let result = tabbi::maintenance::manage(q, |data| {
            deliver(&tx, hwnd, json!({"cmd":"progress","ok":true,"data":data}))
        });
        TASK_RUNNING.store(false, Ordering::Release);
        let restarting = result.as_ref().is_ok_and(|v| v["restarting"] == true);
        let answer = match result {
            Ok(data) => {
                let mut reply = json!({"cmd":"service","op":op,"ok":true});
                reply["data"] = data;
                reply
            }
            Err(e) => json!({"cmd":"service","op":op,"ok":false,"error":e}),
        };
        deliver(&tx, hwnd, answer);
        if restarting {
            // SAFETY: the confirmed installer is waiting for orderly window shutdown.
            unsafe {
                PostMessageW(hwnd as HWND, EXIT, 0, 0);
            }
        }
    });
}
fn tray_check() {
    thread::spawn(|| {
        let Ok(cfg) = tabbi::config::Config::load(&tabbi::data_dir()) else {
            return;
        };
        if cfg.welcome
            || (!cfg.updates.sync && !cfg.updates.auto)
            || platform::foreground().eq_ignore_ascii_case("osu!.exe")
            || TASK_RUNNING.swap(true, Ordering::AcqRel)
        {
            return;
        }
        for (on, op) in [
            (
                cfg.updates.auto
                    && !cfg.updates.repo.is_empty()
                    && tabbi::catalog::updates::publisher(&tabbi::data_dir()).is_ok(),
                "check",
            ),
            (cfg.updates.sync, "sync"),
        ] {
            if on && !SHUTTING_DOWN.load(Ordering::Acquire) {
                let _ = tabbi::maintenance::manage(json!({"op":op,"auto":true}), |_| {});
            }
        }
        TASK_RUNNING.store(false, Ordering::Release);
    });
}
fn watchdog() {
    if SHUTTING_DOWN.load(Ordering::Acquire) || WATCH_RUNNING.swap(true, Ordering::AcqRel) {
        return;
    }
    thread::spawn(|| {
        if ipc::request(&json!({"cmd":"status","revision":0})).is_err() {
            thread::sleep(std::time::Duration::from_millis(400));
            if !SHUTTING_DOWN.load(Ordering::Acquire)
                && ipc::request(&json!({"cmd":"status"})).is_err()
                && RESTARTS.fetch_add(1, Ordering::Relaxed) < 2
            {
                let _ = ipc::ensure_mode(true);
            }
        }
        WATCH_RUNNING.store(false, Ordering::Release);
    });
}
const HTML: &str = include_str!(concat!(env!("OUT_DIR"), "/ui.html"));
fn plugin_source(index: usize) -> Option<String> {
    let index_data: Value =
        serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/sources.json"))).ok()?;
    let url = index_data.as_array()?.get(index)?.as_str()?;
    let path = url
        .strip_prefix("https://github.com/")?
        .trim_end_matches('/');
    (path.split('/').count() >= 2
        && path.split('/').all(|p| {
            !matches!(p, "" | "." | "..")
                && p.bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"-._".contains(&c))
        }))
    .then(|| url.to_owned())
}
#[test]
fn repository_links_are_bundled() {
    assert!(plugin_source(0).is_some());
    assert!(plugin_source(usize::MAX).is_none());
}
const LANGS: &str = include_str!(concat!(env!("OUT_DIR"), "/langs.json"));
const TRAY: u32 = WM_APP + 10;
const RESPONSE: u32 = WM_APP + 11;
const SHOW: u32 = WM_APP + 12;
const EXIT: u32 = WM_APP + 13;
const UNLOAD: u32 = WM_APP + 14;
const RECYCLE: u32 = WM_APP + 15;
static RECYCLED: AtomicBool = AtomicBool::new(false);
static SMOKE_OK: AtomicBool = AtomicBool::new(false);
thread_local! {
 static KEYS:std::cell::Cell<Option<bool>>=const{std::cell::Cell::new(None)};
 static DIRTY:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
 static VIEW:RefCell<Option<ICoreWebView2Controller>>=const{RefCell::new(None)};
 static QUEUE:RefCell<Option<mpsc::Receiver<Value>>>=const{RefCell::new(None)};
 static TASKBAR:std::cell::Cell<u32>=const{std::cell::Cell::new(0)};
}

fn unload() {
    QUEUE.with(|q| q.take());
    DIRTY.with(|d| d.set(false));
    if let Some(ctrl) = VIEW.with(|v| v.take()) {
        // SAFETY: the owner STA closes the controller outside WebView callbacks.
        unsafe {
            let _ = ctrl.Close();
        }
    }
}
fn shortcuts(h: HWND, enabled: bool) -> bool {
    if KEYS.with(|s| s.get()) == Some(enabled) {
        return true;
    }
    if enabled && KEYS.with(|s| s.get()).is_none() {
        return false;
    }
    // SAFETY: the window and the registrations belong to this thread.
    unsafe {
        for i in 1..=10 {
            if enabled {
                let vk = if i == 10 { 0x50 } else { 0x30 + i as u32 };
                if RegisterHotKey(h, i, MOD_ALT | MOD_CONTROL | MOD_NOREPEAT, vk) == 0 {
                    for j in 1..i {
                        UnregisterHotKey(h, j);
                    }
                    KEYS.with(|s| s.set(None));
                    return false;
                }
            } else {
                UnregisterHotKey(h, i);
            }
        }
    }
    KEYS.with(|s| s.set(Some(enabled)));
    true
}
fn setup(h: HWND, smoke: bool) -> Res<ICoreWebView2Controller> {
    let cache = tabbi::data_dir().join("WebView");
    std::fs::create_dir_all(&cache)?;
    let path = wide(&cache.to_string_lossy());
    let (tx, rx) = mpsc::channel();
    CreateCoreWebView2EnvironmentCompletedHandler::wait_for_async_operation(
        Box::new(move |cb| {
            // SAFETY: path is terminated and alive until the call returns.
            unsafe {
                CreateCoreWebView2EnvironmentWithOptions(
                    PCWSTR::null(),
                    PCWSTR(path.as_ptr()),
                    None,
                    &cb,
                )
            }
            .map_err(webview2_com::Error::WindowsError)
        }),
        Box::new(move |hr, env| {
            let _ = tx.send(hr.map(|_| env));
            Ok(())
        }),
    )?;
    let env = rx.recv()??.ok_or("WebView2 Runtime")?;
    let (tx, rx) = mpsc::channel();
    CreateCoreWebView2ControllerCompletedHandler::wait_for_async_operation(
        Box::new(move |cb| {
            // SAFETY: valid parent window on this apartment.
            unsafe { env.CreateCoreWebView2Controller(windows::Win32::Foundation::HWND(h), &cb) }
                .map_err(webview2_com::Error::WindowsError)
        }),
        Box::new(move |hr, ctrl| {
            let _ = tx.send(hr.map(|_| ctrl));
            Ok(())
        }),
    )?;
    let ctrl = rx.recv()??.ok_or("WebView2 controller")?;
    let (tx, rx) = mpsc::sync_channel::<Value>(24);
    let (send, recv) = mpsc::channel();
    QUEUE.with(|q| q.replace(Some(recv)));
    let hwnd = h as usize;
    thread::spawn(move || {
        while let Ok(req) = rx.recv() {
            if req["cmd"] == "service" {
                background(send.clone(), hwnd, req);
                continue;
            }
            let mut answer = ipc::request(&req);
            if req["cmd"] == "status" {
                if let Ok(v) = &mut answer {
                    if v["data"]["config"].is_object() {
                        let data = &mut v["data"];
                        data["version"] = json!(env!("CARGO_PKG_VERSION"));
                        data["publisher"] =
                            json!(tabbi::catalog::updates::publisher(&tabbi::data_dir()).is_ok());
                        data["rollback"] = json!(
                            tabbi::bridge::root()
                                .is_ok_and(|p| p.join(".tabbi-update/previous").is_file())
                        );
                        let history = tabbi::data_dir().join("updates/history.json");
                        if let Ok(raw) = tabbi::read_limited(history, 1 << 20)
                            && let Ok(items) = serde_json::from_slice::<Vec<Value>>(&raw)
                        {
                            data["releaseHistory"] = Value::Array(items);
                        }
                        data["packs"] = json!({"filters":tabbi::maintenance::overlay("filters"),"locales":tabbi::maintenance::overlay("locales")});
                    }
                } else {
                    watchdog()
                }
            }
            let v = answer.unwrap_or_else(|e| json!({"cmd":req["cmd"],"ok":false,"error":e}));
            if send.send(v).is_err() {
                break;
            }
            // SAFETY: posting an integer notification without borrowed data.
            unsafe {
                PostMessageW(hwnd as HWND, RESPONSE, 0, 0);
            }
        }
    });
    // SAFETY: COM callbacks run on the creating STA. Navigation and popup creation
    // are blocked. Only messages from the embedded document are accepted.
    unsafe {
        let web = ctrl.CoreWebView2()?;
        let settings = web.Settings()?;
        settings.SetAreDevToolsEnabled(false)?;
        settings.SetAreDefaultContextMenusEnabled(false)?;
        settings.SetIsStatusBarEnabled(false)?;
        settings.SetAreHostObjectsAllowed(false)?;
        let mut token = 0;
        web.add_ProcessFailed(
            &ProcessFailedEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    let mut reason = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
                    args.ProcessFailedKind(&mut reason)?;
                    if !smoke
                        && matches!(
                            reason,
                            COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED
                                | COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
                        )
                    {
                        PostMessageW(h, RECYCLE, 0, 0);
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        web.add_NewWindowRequested(
            &NewWindowRequestedEventHandler::create(Box::new(|_, args| {
                if let Some(a) = args {
                    a.SetHandled(true)?
                }
                Ok(())
            })),
            &mut token,
        )?;
        let navigated = std::cell::Cell::new(false);
        web.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |_, args| {
                if let Some(a) = args {
                    let mut p = PWSTR::null();
                    a.Uri(&mut p)?;
                    let target = take_pwstr(p);
                    if navigated.replace(true)
                        || (target != "about:blank" && !target.starts_with("data:text/html"))
                    {
                        a.SetCancel(true)?
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        web.add_WebMessageReceived(
            &WebMessageReceivedEventHandler::create(Box::new(move |sender, args| {
                if let Some(a) = args {
                    let mut p = PWSTR::null();
                    a.Source(&mut p)?;
                    if take_pwstr(p) != "about:blank" {
                        return Ok(());
                    }
                    a.TryGetWebMessageAsString(&mut p)?;
                    let msg = take_pwstr(p);
                    if msg.len() > 1024 * 1024 {
                        return Ok(());
                    }
                    if let Ok(req) = serde_json::from_str::<Value>(&msg) {
                        let cmd = req["cmd"].as_str().unwrap_or("");
                        if cmd == "update-ready" {
                            if let Some(dir) = update_directory() {
                                let _ = std::fs::write(
                                    dir.join("ready"),
                                    std::process::id().to_string(),
                                );
                            }
                        } else if smoke && cmd == "smoke-ok" {
                            let second = RECYCLED.swap(true, Ordering::AcqRel);
                            if second {
                                SMOKE_OK.store(true, Ordering::Release);
                            }
                            PostMessageW(h, if second { EXIT } else { RECYCLE }, 0, 0);
                        } else if cmd == "plugin-source" {
                            if let Some(index) = req["index"].as_u64()
                                && let Some(url) = plugin_source(index as usize)
                            {
                                // Only an index into the bundled catalog may open a browser.
                                ShellExecuteW(
                                    h,
                                    w!("open"),
                                    wide(&url).as_ptr(),
                                    null(),
                                    null(),
                                    SW_SHOWNORMAL,
                                );
                            }
                        } else if cmd == "dirty" {
                            DIRTY.with(|d| d.set(req["value"] == true));
                        } else if cmd == "unload" {
                            PostMessageW(h, UNLOAD, 0, 0);
                        } else if matches!(
                            cmd,
                            "status"
                                | "previous"
                                | "safe-mode"
                                | "service"
                                | "analyze"
                                | "conflicts"
                                | "history"
                                | "restore"
                                | "preview-import"
                                | "validate-profile"
                                | "save"
                                | "startup"
                                | "profile"
                                | "detect"
                                | "export"
                                | "diagnostics"
                                | "add-device"
                                | "record"
                                | "capture"
                                | "import"
                        ) && let Err(std::sync::mpsc::TrySendError::Full(req) | std::sync::mpsc::TrySendError::Disconnected(req)) = tx.try_send(req)
                            && let Some(w) = sender
                        {
                            let s =
                                wide(&json!({"cmd":req["cmd"],"op":req["op"],"ok":false,"error":"IPC busy"}).to_string());
                            w.PostWebMessageAsJson(PCWSTR(s.as_ptr()))?;
                        }
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        let html = if smoke {
            HTML.replace("</body>",r#"<script nonce="__TABBI_NONCE__">chrome.webview.addEventListener('message',e=>{if(e.data.ok && e.data.cmd==='status' && e.data.data.models>=361 && document.querySelector('#main').children.length) chrome.webview.postMessage(JSON.stringify({cmd:'smoke-ok'}))})</script></body>"#)
        } else if update_directory().is_some() {
            HTML.replace("</body>",r#"<script nonce="__TABBI_NONCE__">chrome.webview.addEventListener('message',e=>{if(e.data.ok && e.data.cmd==='status' && e.data.data.config && document.querySelector('#main').children.length) chrome.webview.postMessage(JSON.stringify({cmd:'update-ready'}))},{once:false})</script></body>"#)
        } else {
            HTML.to_owned()
        };
        use windows_sys::Win32::Security::Cryptography::{
            BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom,
        };
        let mut nonce = [0u8; 16];
        // SAFETY: the OS writes exactly the length of our live nonce buffer.
        if BCryptGenRandom(
            null_mut(),
            nonce.as_mut_ptr(),
            nonce.len() as u32,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        ) != 0
        {
            return Err("WebView nonce generation failed".into());
        }
        let html = html.replace(
            "__TABBI_NONCE__",
            &format!("{:032x}", u128::from_le_bytes(nonce)),
        );
        web.NavigateToString(PCWSTR(wide(&html).as_ptr()))?;
    }
    Ok(ctrl)
}
fn resize(hwnd: HWND) {
    // SAFETY: WM_SIZE is handled on the owner thread, RECT is written synchronously.
    unsafe {
        let mut r = RECT::default();
        GetClientRect(hwnd, &mut r);
        VIEW.with_borrow(|slot| {
            if let Some(c) = slot {
                let _ = c.SetBounds(windows::Win32::Foundation::RECT {
                    left: 0,
                    top: 0,
                    right: r.right,
                    bottom: r.bottom,
                });
                let _ = c.SetIsVisible(IsWindowVisible(hwnd) != 0 && IsIconic(hwnd) == 0);
            }
        });
    }
}
fn tray(h: HWND, op: u32) -> bool {
    // SAFETY: use an executable resource and correctly sized notification structure.
    unsafe {
        let mut n = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: h,
            uID: 1,
            uFlags: NIF_ICON | NIF_TIP | NIF_MESSAGE,
            uCallbackMessage: TRAY,
            hIcon: LoadIconW(GetModuleHandleW(null()), 1usize as _),
            ..Default::default()
        };
        n.szTip[..6].copy_from_slice(&wide("Tabbi"));
        Shell_NotifyIconW(op, &n) != 0
    }
}
fn menu(h: HWND) {
    let v = ipc::request(&json!({"cmd":"status"})).unwrap_or_default();
    let cfg = &v["data"]["config"];
    let enabled = cfg["enabled"] == true;
    let lang = cfg["language"].as_str().unwrap_or("auto");
    let langs: Value = serde_json::from_str(LANGS).unwrap_or_default();
    let mut buffer = [0u16; 85];
    // SAFETY: the length in UTF-16 code units matches buffer.
    let len = unsafe {
        windows_sys::Win32::Globalization::GetUserDefaultLocaleName(buffer.as_mut_ptr(), 85)
    };
    let locale = String::from_utf16_lossy(&buffer[..len.saturating_sub(1).max(0) as usize]);
    let auto = match locale.split('-').next().unwrap_or("en") {
        "pt" => "pt-BR",
        "zh" => "zh-CN",
        s => s,
    }
    .to_owned();
    let key = if lang == "auto" { auto.as_str() } else { lang };
    let label = |s: &str| {
        wide(
            langs[key][s]
                .as_str()
                .or_else(|| langs["en"][s].as_str())
                .unwrap_or("Tabbi"),
        )
    };
    // SAFETY: only command IDs returned by Windows are consumed, no pointers escape.
    unsafe {
        let popup = CreatePopupMenu();
        if popup.is_null() {
            return;
        }
        for (id, key) in [
            (1, "tray_open"),
            (2, if enabled { "tray_pause" } else { "tray_resume" }),
        ] {
            AppendMenuW(popup, MF_STRING, id, label(key).as_ptr());
        }
        if let Some(list) = cfg["profiles"].as_array() {
            AppendMenuW(popup, MF_SEPARATOR, 0, null());
            for (i, p) in list.iter().take(12).enumerate() {
                let name = p["name"].as_str().unwrap_or("").replace('&', "&&");
                AppendMenuW(
                    popup,
                    MF_STRING
                        | if p["name"] == cfg["active"] {
                            MF_CHECKED
                        } else {
                            0
                        },
                    10 + i,
                    wide(&name).as_ptr(),
                );
            }
        }
        AppendMenuW(popup, MF_SEPARATOR, 0, null());
        AppendMenuW(popup, MF_STRING, 3, label("tray_exit").as_ptr());
        let mut pt = POINT::default();
        GetCursorPos(&mut pt);
        SetForegroundWindow(h);
        let cmd = TrackPopupMenu(
            popup,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            pt.x,
            pt.y,
            0,
            h,
            null(),
        );
        DestroyMenu(popup);
        match cmd {
            1 => {
                PostMessageW(h, SHOW, 0, 0);
            }
            2 => {
                let _ = ipc::request(&json!({"cmd":"enable","enabled":!enabled}));
            }
            3 => {
                PostMessageW(h, EXIT, 0, 0);
            }
            10..=21 => {
                let _ = ipc::request(
                    &json!({"cmd":"profile","name":cfg["profiles"][(cmd-10) as usize]["name"]}),
                );
            }
            _ => {}
        }
    }
}
unsafe extern "system" fn wnd(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // SAFETY: Win32 supplies these message arguments. Only WM_DPICHANGED carries
    // a borrowed RECT and the pointer is used strictly during this callback.
    unsafe {
        match msg {
            WM_SIZE | WM_SHOWWINDOW => resize(h),
            WM_DPICHANGED if l != 0 => {
                let r = *(l as *const RECT);
                SetWindowPos(
                    h,
                    null_mut(),
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                resize(h)
            }
            RESPONSE => QUEUE.with_borrow(|q| {
                if let Some(rx) = q {
                    while let Ok(mut v) = rx.try_recv() {
                        if let Some(on) = v["data"]["hotkeys"].as_bool() {
                            v["data"]["shortcut_error"] = json!(!shortcuts(h, on));
                        }
                        VIEW.with_borrow(|slot| {
                            if let Some(c) = slot
                                && let Ok(web) = c.CoreWebView2()
                            {
                                let _ =
                                    web.PostWebMessageAsJson(PCWSTR(wide(&v.to_string()).as_ptr()));
                            }
                        })
                    }
                }
            }),
            TRAY => match l as u32 {
                WM_LBUTTONUP => {
                    PostMessageW(h, SHOW, 0, 0);
                }
                WM_RBUTTONUP => menu(h),
                _ => {}
            },
            SHOW => {
                ShowWindow(h, SW_RESTORE);
                SetForegroundWindow(h);
                resize(h)
            }
            WM_CLOSE if DIRTY.with(|d| d.get()) => VIEW.with_borrow(|slot| {
                if let Some(c) = slot
                    && let Ok(web) = c.CoreWebView2()
                {
                    let _ = web.PostWebMessageAsJson(PCWSTR(w!(r#"{"cmd":"closing","ok":true}"#)));
                }
            }),
            WM_CLOSE | UNLOAD => {
                ShowWindow(h, SW_HIDE);
                unload();
            }
            WM_HOTKEY if KEYS.with(|s| s.get()) == Some(true) && (1..=10).contains(&w) => {
                thread::spawn(move || {
                    let req = if w == 10 {
                        json!({"cmd":"enable","enabled":false})
                    } else {
                        json!({"cmd":"profile","index":w-1})
                    };
                    let _ = ipc::request(&req);
                });
            }
            WM_POWERBROADCAST if w == 4 => {
                // PBT_APMSUSPEND. Never block the window procedure on HID I/O.
                thread::spawn(|| {
                    let _ = ipc::request(&json!({"cmd":"suspend"}));
                });
                return 1;
            }
            WM_POWERBROADCAST if w == 18 => {
                SetTimer(h, 1120, 750, None);
                return 1;
            }
            WM_DISPLAYCHANGE | WM_DEVICECHANGE => {
                SetTimer(h, 1121, 500, None);
            }
            WM_TIMER if w == 1123 => {
                if VIEW.with_borrow(Option::is_none) {
                    tray_check()
                }
            }
            WM_TIMER if w == 1122 => {
                if VIEW.with_borrow(Option::is_none) {
                    watchdog()
                }
            }
            WM_TIMER if matches!(w, 1120 | 1121) => {
                KillTimer(h, w);
                thread::spawn(move || {
                    let _ = ipc::request(&json!({"cmd":"refresh","resume":w==1120}));
                });
            }
            EXIT => {
                DestroyWindow(h);
            }
            WM_TIMER if w == 1117 => {
                DestroyWindow(h);
            }
            WM_DESTROY => {
                SHUTTING_DOWN.store(true, Ordering::Release);
                shortcuts(h, false);
                tray(h, NIM_DELETE);
                PostQuitMessage(0);
            }
            _ if msg != 0 && TASKBAR.with(|v| v.get()) == msg => {
                tray(h, NIM_ADD);
            }
            _ => return DefWindowProcW(h, msg, w, l),
        }
        0
    }
}
fn update_directory() -> Option<std::path::PathBuf> {
    let mut args = std::env::args().skip(1);
    if args.next()?.as_str() != "--updated" {
        return None;
    }
    let id = args.next()?;
    let dir = tabbi::bridge::root().ok()?.join(".tabbi-update");
    (id.len() == 32
        && id.bytes().all(|b| b.is_ascii_hexdigit())
        && tabbi::read_limited(dir.join("pending"), 32).ok()? == id.as_bytes())
    .then(|| dir.join(id))
}

fn run(smoke: bool) -> Res<()> {
    let tray_only = std::env::args().any(|a| a == "--tray");
    let exit = std::env::args().any(|a| a == "--exit");
    let class = wide(&format!("Tabbi-{}", tabbi::data_dir().display()));
    // SAFETY: main STA owns all HWND and COM resources through the message loop.
    unsafe {
        platform::dpi();
        let old = FindWindowW(class.as_ptr(), null());
        if !old.is_null() {
            if smoke {
                return Err("Tabbi already running".into());
            }
            if !exit && std::env::args().any(|a| a == "--safe-mode") {
                ipc::request(&json!({"cmd":"safe-mode"}))?;
            }
            PostMessageW(old, if exit { EXIT } else { SHOW }, 0, 0);
            return Ok(());
        }
        if exit {
            return Ok(());
        }
        if !smoke
            && update_directory().is_none()
            && tabbi::bridge::root().is_ok_and(|p| p.join(".tabbi-update/pending").is_file())
        {
            tabbi::maintenance::manage(json!({"op":"recover"}), |_| {})?;
            return Ok(());
        }
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        if smoke
            && (!std::env::current_exe()?
                .with_file_name("portable.flag")
                .exists()
                || tabbi::data_dir().join("settings.json").exists())
        {
            return Err("Self-test requires clean portable directory".into());
        }
        let instance = GetModuleHandleW(null());
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wnd),
            hInstance: instance,
            lpszClassName: class.as_ptr(),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hIcon: LoadIconW(instance, 1usize as _),
            ..Default::default()
        };
        if RegisterClassW(&wc) == 0 {
            return Err(tabbi::error().into());
        }
        let dpi = GetDpiForSystem() as i32;
        let width = (1100 * dpi / 96).min(GetSystemMetrics(SM_CXSCREEN) - 40);
        let height = (760 * dpi / 96).min(GetSystemMetrics(SM_CYSCREEN) - 80);
        let h = CreateWindowExW(
            0,
            class.as_ptr(),
            w!("Tabbi"),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            width,
            height,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if h.is_null() {
            return Err(tabbi::error().into());
        }
        TASKBAR.with(|v| v.set(RegisterWindowMessageW(w!("TaskbarCreated"))));
        let hidden = !smoke && tray_only && tray(h, NIM_ADD);
        if !hidden {
            let ctrl = setup(h, smoke)?;
            VIEW.with(|slot| slot.replace(Some(ctrl)));
        }
        ipc::ensure_mode(std::env::args().any(|a| a == "--safe-mode"))?;
        if !smoke {
            SetTimer(h, 1122, 5000, None);
            SetTimer(h, 1123, 86400000, None);
            if hidden {
                tray_check()
            }
        }
        KEYS.with(|s| s.set(Some(false)));
        if hidden && let Ok(v) = ipc::request(&json!({"cmd":"status"})) {
            shortcuts(h, v["data"]["hotkeys"] == true);
        }
        if smoke {
            SetTimer(h, 1117, 10000, None);
        } else if !hidden {
            if !tray_only {
                tray(h, NIM_ADD);
            }
            ShowWindow(h, SW_SHOW);
        }
        resize(h);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if msg.message == RECYCLE && msg.hwnd == h && VIEW.with_borrow(Option::is_some) {
                if !smoke && RECYCLED.swap(true, Ordering::AcqRel) {
                    return Err("WebView2 stopped repeatedly. Restart Tabbi.".into());
                }
                unload();
                SMOKE_OK.store(false, Ordering::Release);
                let c = setup(h, smoke)?;
                VIEW.with(|slot| slot.replace(Some(c)));
                resize(h);
                continue;
            }
            if msg.message == SHOW && msg.hwnd == h && VIEW.with_borrow(Option::is_none) {
                match setup(h, false) {
                    Ok(c) => {
                        VIEW.with(|slot| slot.replace(Some(c)));
                    }
                    Err(e) => {
                        MessageBoxW(
                            h,
                            wide(&format!("Microsoft Edge WebView2\n{e}")).as_ptr(),
                            w!("Tabbi"),
                            MB_ICONERROR,
                        );
                        continue;
                    }
                }
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        unload();
        let _ = ipc::request(&json!({"cmd":"quit"}));
        CoUninitialize();
        if smoke && !SMOKE_OK.load(Ordering::Acquire) {
            return Err("WebView2 smoke timeout".into());
        }
    }
    Ok(())
}
fn main() {
    let smoke = std::env::args().any(|a| a == "--self-test");
    if let Err(e) = run(smoke) {
        if smoke || update_directory().is_some() {
            eprintln!("{e}");
        } else {
            // SAFETY: the terminated error string remains valid for the modal call.
            unsafe {
                MessageBoxW(
                    null_mut(),
                    wide(&format!("Tabbi · Microsoft Edge WebView2\n{e}")).as_ptr(),
                    w!("Tabbi"),
                    MB_ICONERROR,
                );
            }
        }
        std::process::exit(1)
    }
}
