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
fn name() -> Result<Vec<u16>> {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut hash = DefaultHasher::new();
    crate::data_dir().hash(&mut hash);
    Ok(wide(&format!(
        r"\\.\pipe\Tabbi-v1-{}-{:x}",
        sid()?,
        hash.finish()
    )))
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
        let n = u32::from_le_bytes(len) as usize;
        if n > MAX {
            return Err("IPC 1 MiB".into());
        }
        let mut buf = vec![0; n];
        read(&mut buf)?;
        serde_json::from_slice(&buf).map_err(|e| e.to_string())
    }
    fn write(&self, v: &Value) -> Result<()> {
        let buf = serde_json::to_vec(v).map_err(|e| e.to_string())?;
        if buf.len() > MAX {
            return Err("IPC 1 MiB".into());
        }
        for bytes in [&(buf.len() as u32).to_le_bytes()[..], buf.as_slice()] {
            if self.operation(Op::Write(bytes), 2000)? != bytes.len() {
                return Err("IPC write".into());
            }
        }
        Ok(())
    }
    pub fn serve(&mut self, handler: impl FnOnce(Value) -> Result<Value>) -> Result<()> {
        if self.operation(Op::Connect, 250)? == 0 {
            return Ok(());
        }
        let result = (|| {
            let req = self.read()?;
            let cmd = req["cmd"].as_str().unwrap_or("").to_string();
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
