//! Single-client, length-prefixed JSON over a local, user-only Windows pipe.
use crate::{Result, error, platform::Handle, wide};
use serde_json::{Value, json};
use std::{
    ptr::{null, null_mut},
    sync::OnceLock,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::*,
    Security::{Authorization::*, *},
    Storage::FileSystem::*,
    System::{IO::*, Pipes::*, Threading::*},
};
const MAX: usize = 1024 * 1024;
struct Local(*mut std::ffi::c_void);
impl Drop for Local {
    fn drop(&mut self) {
        // SAFETY: allocation returned by a Win32 API documenting LocalFree.
        unsafe {
            LocalFree(self.0);
        }
    }
}
fn sid() -> Result<&'static str> {
    static SID: OnceLock<String> = OnceLock::new();
    if let Some(s) = SID.get() {
        return Ok(s);
    }
    // SAFETY: token storage is pointer aligned. SID is copied before releasing storage.
    unsafe {
        let mut raw = null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut raw) == 0 {
            return Err(error());
        }
        let h = Handle::new(raw)?;
        let mut buf = [0usize; 128];
        let mut len = 0;
        if GetTokenInformation(
            h.0,
            TokenUser,
            buf.as_mut_ptr().cast(),
            size_of_val(&buf) as u32,
            &mut len,
        ) == 0
        {
            return Err(error());
        }
        let mut ptr = null_mut();
        if ConvertSidToStringSidW((*(buf.as_ptr().cast::<TOKEN_USER>())).User.Sid, &mut ptr) == 0 {
            return Err(error());
        }
        let _owned = Local(ptr.cast());
        let mut n = 0;
        while *ptr.add(n) != 0 {
            n += 1
        }
        let text = String::from_utf16_lossy(std::slice::from_raw_parts(ptr, n));
        Ok(SID.get_or_init(|| text))
    }
}
fn name() -> Result<&'static [u16]> {
    use std::hash::{DefaultHasher, Hash, Hasher};
    static NAME: OnceLock<Vec<u16>> = OnceLock::new();
    let user = sid()?;
    Ok(NAME.get_or_init(|| {
        let mut hash = DefaultHasher::new();
        crate::data_dir().hash(&mut hash);
        wide(&format!(r"\\.\pipe\Tabbi-v1-{user}-{:x}", hash.finish()))
    }))
}
// Bind both peers to the installed application directory. The SID is still
// authoritative for user separation. Paths cannot protect a compromised account.
fn peer(file: HANDLE, server: bool) -> Result<bool> {
    let mut pid = 0;
    let mut short = [0u16; MAX_PATH as usize];
    let mut long;
    let mut image = &mut short[..];
    let mut len = image.len() as u32;
    // SAFETY: the connected pipe stays open. Query only the kernel-reported
    // process, keep its handle alive through the bounded image-name query.
    unsafe {
        let ok = if server {
            GetNamedPipeServerProcessId(file, &mut pid)
        } else {
            GetNamedPipeClientProcessId(file, &mut pid)
        };
        if ok == 0 || pid == 0 {
            return Err(error());
        }
        let process = Handle::new(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid))?;
        if QueryFullProcessImageNameW(process.0, 0, image.as_mut_ptr(), &mut len) == 0 {
            let err = std::io::Error::last_os_error();
            if err.raw_os_error() != Some(ERROR_INSUFFICIENT_BUFFER as i32) {
                return Err(err.to_string());
            }
            long = vec![0u16; 32768];
            image = &mut long;
            len = image.len() as u32;
            if QueryFullProcessImageNameW(process.0, 0, image.as_mut_ptr(), &mut len) == 0 {
                return Err(error());
            }
        }
    }
    use std::os::windows::ffi::OsStringExt;
    let path = std::path::PathBuf::from(std::ffi::OsString::from_wide(&image[..len as usize]));
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    if allowed_image(&exe, &path, server) {
        Ok(path
            .file_name()
            .unwrap_or_default()
            .eq_ignore_ascii_case("poll.exe"))
    } else {
        Err("Unexpected IPC peer".into())
    }
}
fn allowed_image(exe: &std::path::Path, path: &std::path::Path, server: bool) -> bool {
    let name = path.file_name().unwrap_or_default();
    exe.parent() == path.parent()
        && (name.eq_ignore_ascii_case("tabbi-cli.exe")
            || (!server
                && (name.eq_ignore_ascii_case("Tabbi.exe")
                    || name.eq_ignore_ascii_case("poll.exe"))))
}
fn frame_len(bytes: [u8; 4]) -> Result<usize> {
    let n = u32::from_le_bytes(bytes) as usize;
    if !(2..=MAX).contains(&n) {
        return Err("IPC length".into());
    }
    Ok(n)
}
pub struct Pipe {
    file: Handle,
    event: Handle,
}
impl Pipe {
    pub fn server() -> Result<Self> {
        // Elevated tokens may default to the Administrators group as owner.
        // Match the exact per-user owner check in client() for every token.
        let user = sid()?;
        let acl = wide(&format!("O:{user}D:P(A;;GA;;;{user})"));
        // SAFETY: descriptor remains alive through CreateNamedPipe. Remote clients rejected.
        unsafe {
            let mut ptr = null_mut();
            if ConvertStringSecurityDescriptorToSecurityDescriptorW(
                acl.as_ptr(),
                1,
                &mut ptr,
                null_mut(),
            ) == 0
            {
                return Err(error());
            }
            let _mem = Local(ptr);
            let security = SECURITY_ATTRIBUTES {
                nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: ptr,
                bInheritHandle: 0,
            };
            let file = Handle::new(CreateNamedPipeW(
                name()?.as_ptr(),
                PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE | FILE_FLAG_OVERLAPPED,
                PIPE_TYPE_BYTE | PIPE_REJECT_REMOTE_CLIENTS,
                1,
                65536,
                65536,
                500,
                &security,
            ))?;
            Ok(Self {
                file,
                event: Handle::event()?,
            })
        }
    }
    fn client() -> Result<Self> {
        let name = name()?;
        // SAFETY: client cannot be impersonated. Check owner before sending user settings.
        unsafe {
            let open = || {
                CreateFileW(
                    name.as_ptr(),
                    GENERIC_READ | GENERIC_WRITE,
                    0,
                    null(),
                    OPEN_EXISTING,
                    FILE_FLAG_OVERLAPPED | SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION,
                    null_mut(),
                )
            };
            let mut raw = open();
            if raw == INVALID_HANDLE_VALUE && GetLastError() == ERROR_PIPE_BUSY {
                WaitNamedPipeW(name.as_ptr(), 1500);
                raw = open()
            }
            let file = Handle::new(raw)?;
            peer(file.0, true)?;
            let mut owner = null_mut();
            let mut desc = null_mut();
            let code = GetSecurityInfo(
                file.0,
                SE_KERNEL_OBJECT,
                OWNER_SECURITY_INFORMATION,
                &mut owner,
                null_mut(),
                null_mut(),
                null_mut(),
                &mut desc,
            );
            if code != 0 {
                return Err(std::io::Error::from_raw_os_error(code as i32).to_string());
            }
            let _mem = Local(desc);
            let mut expected = null_mut();
            if ConvertStringSidToSidW(wide(sid()?).as_ptr(), &mut expected) == 0 {
                return Err(error());
            }
            let _sid = Local(expected);
            if owner.is_null() || EqualSid(owner, expected) == 0 {
                return Err("IPC owner".into());
            }
            Ok(Self {
                file,
                event: Handle::event()?,
            })
        }
    }
    fn operation(&self, op: Op<'_>, ms: u32) -> Result<usize> {
        // SAFETY: each file has only one pending operation. On timeout, cancel and
        // drain it before returning ownership of stack storage to the caller.
        unsafe {
            let h = self.file.0;
            let mut ov = OVERLAPPED {
                hEvent: self.event.0,
                ..Default::default()
            };
            let mut n = 0;
            ResetEvent(self.event.0);
            let connect = matches!(op, Op::Connect);
            let ok = match op {
                Op::Connect => ConnectNamedPipe(h, &mut ov),
                Op::Read(b) => ReadFile(h, b.as_mut_ptr(), b.len() as u32, &mut n, &mut ov),
                Op::Write(b) => WriteFile(h, b.as_ptr(), b.len() as u32, &mut n, &mut ov),
            };
            if ok == 0 {
                let code = GetLastError();
                if connect && code == ERROR_PIPE_CONNECTED {
                    return Ok(1);
                }
                if code != ERROR_IO_PENDING {
                    return Err(std::io::Error::from_raw_os_error(code as i32).to_string());
                }
                if GetOverlappedResultEx(h, &ov, &mut n, ms, 0) == 0 {
                    let code = GetLastError();
                    CancelIoEx(h, &ov);
                    if GetOverlappedResult(h, &ov, &mut n, 1) == 0 {
                        if connect && code == WAIT_TIMEOUT {
                            return Ok(0);
                        }
                        return Err(std::io::Error::from_raw_os_error(code as i32).to_string());
                    }
                }
            }
            Ok(if connect { 1 } else { n as usize })
        }
    }
    fn read(&self) -> Result<Value> {
        let start = Instant::now();
        let read = |mut b: &mut [u8]| -> Result<()> {
            while !b.is_empty() {
                if start.elapsed() > Duration::from_secs(3) {
                    return Err("IPC timeout".into());
                }
                let n = self.operation(Op::Read(b), 2500)?;
                if n == 0 {
                    return Err("IPC EOF".into());
                }
                b = &mut b[n..];
            }
            Ok(())
        };
        let mut len = [0u8; 4];
        read(&mut len)?;
        let n = frame_len(len)?;
        let mut buf = vec![0; n];
        read(&mut buf)?;
        serde_json::from_slice(&buf).map_err(|e| e.to_string())
    }
    fn write(&self, v: &Value) -> Result<()> {
        // A byte pipe preserves the length prefix without a second overlapped write.
        let mut frame = Vec::with_capacity(256);
        frame.extend_from_slice(&[0; 4]);
        serde_json::to_writer(&mut frame, v).map_err(|e| e.to_string())?;
        let n = frame.len() - 4;
        if n > MAX {
            return Err("IPC 1 MiB".into());
        }
        frame[..4].copy_from_slice(&(n as u32).to_le_bytes());
        if self.operation(Op::Write(&frame), 2000)? != frame.len() {
            return Err("IPC write".into());
        }
        Ok(())
    }
    pub fn serve(&mut self, handler: impl FnOnce(Value) -> Result<Value>) -> Result<()> {
        if self.operation(Op::Connect, 250)? == 0 {
            return Ok(());
        }
        let result = (|| {
            let read_only = peer(self.file.0, false)?;
            let req = self.read()?;
            let cmd = req["cmd"]
                .as_str()
                .filter(|s| !s.is_empty() && s.len() <= 48)
                .ok_or("IPC command")?
                .to_owned();
            if read_only && cmd != "status" {
                return Err("Read-only IPC peer".into());
            }
            let res = match handler(req) {
                Ok(v) => {
                    let mut response = json!({"cmd":cmd,"ok":true});
                    response["data"] = v;
                    response
                }
                Err(e) => json!({"cmd":cmd,"ok":false,"error":e}),
            };
            self.write(&res)?;
            self.operation(Op::Read(&mut [0u8; 1]), 500)?;
            Ok(())
        })();
        // SAFETY: all requests have completed. Ack replaces unbounded FlushFileBuffers.
        unsafe {
            DisconnectNamedPipe(self.file.0);
        }
        result
    }
}
enum Op<'a> {
    Connect,
    Read(&'a mut [u8]),
    Write(&'a [u8]),
}
pub fn request(req: &Value) -> Result<Value> {
    let pipe = Pipe::client()?;
    pipe.write(req)?;
    let v = pipe.read()?;
    pipe.operation(Op::Write(&[1]), 500)?;
    if v["cmd"] != req["cmd"] || !v["ok"].is_boolean() {
        return Err("Unexpected IPC reply".into());
    }
    Ok(v)
}
pub fn ensure() -> Result<()> {
    ensure_mode(false)
}
pub fn ensure_mode(safe: bool) -> Result<()> {
    let status = json!({"cmd":"status"});
    if request(&status).is_ok() {
        return Ok(());
    }
    let exe = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name("tabbi-cli.exe");
    let mode = if safe { " --safe-mode" } else { "" };
    let cmd = wide(&format!(r#""{}" daemon{}"#, exe.display(), mode));
    let mut info = PROCESS_INFORMATION::default();
    let startup = STARTUPINFOW {
        cb: size_of::<STARTUPINFOW>() as u32,
        ..Default::default()
    };
    // SAFETY: explicit executable, mutable command line, no inherited handles.
    let mut cmd = cmd;
    if unsafe {
        CreateProcessW(
            wide(&exe.to_string_lossy()).as_ptr(),
            cmd.as_mut_ptr(),
            null(),
            null(),
            0,
            CREATE_NO_WINDOW,
            null(),
            null(),
            &startup,
            &mut info,
        )
    } == 0
    {
        return Err(error());
    }
    let _thread = Handle::new(info.hThread)?;
    let child = Handle::new(info.hProcess)?;
    let mut last_error = String::new();
    for _ in 0..60 {
        std::thread::sleep(Duration::from_millis(50));
        match request(&status) {
            Ok(_) => return Ok(()),
            Err(e) => last_error = e,
        }
        // SAFETY: owned process handle is valid for this wait.
        if unsafe { WaitForSingleObject(child.0, 0) } == WAIT_OBJECT_0 {
            return Err(format!("Tabbi daemon exited during startup ({last_error})"));
        }
    }
    Err(format!("Tabbi daemon startup timeout ({last_error})"))
}

#[test]
fn ipc_identity_and_frame_limits() {
    use std::path::Path;
    let gui = Path::new(r"C:\Tabbi\Tabbi.exe");
    let cli = gui.with_file_name("tabbi-cli.exe");
    assert!(allowed_image(gui, &cli, true));
    assert!(allowed_image(&cli, gui, false));
    assert!(!allowed_image(&cli, gui, true));
    assert!(!allowed_image(
        gui,
        Path::new(r"C:\other\tabbi-cli.exe"),
        true
    ));
    assert!(!allowed_image(
        &cli,
        &cli.with_file_name("other.exe"),
        false
    ));
    for n in [0u32, 1, 2, MAX as u32, MAX as u32 + 1, u32::MAX] {
        assert_eq!(
            frame_len(n.to_le_bytes()).is_ok(),
            (2..=MAX as u32).contains(&n)
        );
    }
}
