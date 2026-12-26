//! Optional original OTD extensions. No managed runtime in the HID process.
use crate::{Result, catalog::Model, config::Profile, pipeline::Pipeline};
use serde_json::{Value, json};
use std::{
    io::{Read, Write},
    os::windows::{fs::OpenOptionsExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};
use tabbi_protocols::Pen;
use windows_sys::{Win32::Security::Cryptography::CryptHashCertificate2, core::w};

pub fn root() -> Result<PathBuf> {
    std::env::current_exe()
        .map(|mut p| {
            p.pop();
            p
        })
        .map_err(|e| e.to_string())
}
pub fn hash(data: &[u8]) -> Result<String> {
    let mut digest = [0u8; 32];
    let mut len = 32;
    // SAFETY: input and digest buffers outlive this synchronous call.
    if unsafe {
        CryptHashCertificate2(
            w!("SHA256"),
            0,
            std::ptr::null(),
            data.as_ptr(),
            data.len().try_into().map_err(|_| "size")?,
            digest.as_mut_ptr(),
            &mut len,
        )
    } == 0
        || len != 32
    {
        return Err(crate::error());
    }
    Ok(digest.iter().map(|v| format!("{v:02X}")).collect())
}
fn hash_file(file: &std::fs::File) -> Result<String> {
    use std::{os::windows::io::AsRawHandle, ptr::null};
    use windows_sys::Win32::{Foundation::CloseHandle, System::Memory::*};
    let size = file.metadata().map_err(|e| e.to_string())?.len();
    if !(1..=160 << 20).contains(&size) {
        return Err("Service size".into());
    }
    // SAFETY: the read-only, non-shared-for-write file remains open through spawn.
    // The slice never escapes the mapped view. No executable mapping is created.
    unsafe {
        let mapping = CreateFileMappingW(file.as_raw_handle(), null(), PAGE_READONLY, 0, 0, null());
        if mapping.is_null() {
            return Err(crate::error());
        }
        let view = MapViewOfFile(mapping, FILE_MAP_READ, 0, 0, size as usize);
        CloseHandle(mapping);
        if view.Value.is_null() {
            return Err(crate::error());
        }
        let digest = hash(std::slice::from_raw_parts(
            view.Value.cast::<u8>(),
            size as usize,
        ));
        UnmapViewOfFile(view);
        digest
    }
}
// An independently updated host must have a publisher-signed digest. A local
// data-folder certificate must never authorize a different executable.
fn signed_host(path: &Path, digest: &str) -> bool {
    use crate::catalog::updates::{PUBLISHER, verify};
    use base64::{Engine, engine::general_purpose::STANDARD};
    let proof = || -> Option<Value> {
        if PUBLISHER.is_empty() {
            return None;
        }
        let file = std::fs::File::open(path.parent()?.join("licenses/Tabbi-host.txt")).ok()?;
        let mut encoded = String::new();
        file.take(65537).read_to_string(&mut encoded).ok()?;
        if encoded.len() > 65536 {
            return None;
        }
        let bytes = STANDARD.decode(encoded.trim()).ok()?;
        serde_json::from_slice(&verify(&bytes, PUBLISHER).ok()?).ok()
    };
    proof().is_some_and(|p| {
        p["format"] == "Tabbi.binary.1"
            && p["target"] == "win-x64"
            && p["protocol"] == 1
            && p["component"] == "host"
            && p["sha256"] == digest
    })
}

pub fn spawn_at(path: &Path, root: &Path, dir: &Path) -> Result<Child> {
    let pin = env!("TABBI_SERVICE_SHA256");
    if pin.len() != 64 {
        return Err("Build scripts/host.ps1 before Cargo".into());
    }
    let f = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(path)
        .map_err(|e| e.to_string())?;
    let digest = hash_file(&f)?;
    if digest != pin && digest != env!("TABBI_NET_SHA256") && !signed_host(path, &digest) {
        return Err("Tabbi.Service.exe SHA-256".into());
    }
    let mut cmd = Command::new(path);
    // Do not hand build tokens, cloud credentials or runtime startup hooks to DLLs.
    cmd.env_clear();
    for key in [
        "SystemRoot",
        "WINDIR",
        "TEMP",
        "TMP",
        "USERPROFILE",
        "LOCALAPPDATA",
        "APPDATA",
        "PROGRAMDATA",
        "ProgramFiles",
        "ProgramFiles(x86)",
        "ProgramW6432",
        "USERNAME",
        "USERDOMAIN",
        "COMPUTERNAME",
        "PROCESSOR_ARCHITECTURE",
        "NUMBER_OF_PROCESSORS",
    ] {
        if let Some(value) = std::env::var_os(key) {
            cmd.env(key, value);
        }
    }
    if let Some(win) = std::env::var_os("SystemRoot") {
        cmd.env("PATH", Path::new(&win).join("System32"));
    }
    let child = cmd
        .arg(root)
        .arg(dir)
        .current_dir(root)
        .creation_flags(0x08000000)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string());
    drop(f);
    child
}
pub fn spawn() -> Result<Child> {
    let root = root()?;
    spawn_at(&root.join("Tabbi.Service.exe"), &root, &crate::data_dir())
}
pub struct Bridge {
    child: Child,
    input: Option<ChildStdin>,
    response: mpsc::Receiver<[u8; 32]>,
    errors: mpsc::Receiver<String>,
    flags: u8,
    first: bool,
    buffer: Vec<u8>,
}
impl Bridge {
    pub fn start(p: &Profile, m: &Model, map: &Pipeline) -> Result<Self> {
        if !p.has_extensions() {
            return Err("No enabled extensions".into());
        }
        let (input, display) = map.areas();
        let q = json!({"op":"run","extensions":p.extensions.iter().filter(|e|e.enabled).collect::<Vec<_>>(),
        "mode":p.mode,"sensitivity":[p.sensitivity_x,p.sensitivity_y],"reset_ms":p.reset_ms,"disable_tilt":p.disable_tilt,"disable_pressure":p.disable_pressure,"bypass":p.bypass,"tablet":m,"input":input,"display":display,"rotation":p.rotation,"clip":p.clip,"limit":p.limit});
        let root = root()?;
        Self::connect(
            spawn_at(&root.join("Tabbi.Service.exe"), &root, &crate::data_dir())?,
            q,
        )
    }
    fn connect(mut child: Child, q: Value) -> Result<Self> {
        let mut stdout = child.stdout.take().unwrap();
        let stderr = child.stderr.take().unwrap();
        let mut input = child.stdin.take().unwrap();
        let (ready, writer) = mpsc::sync_channel(1);
        let (tx, response) = mpsc::sync_channel(1);
        let (err, errors) = mpsc::sync_channel(1);
        thread::spawn(move || {
            let mut s = String::new();
            let _ = stderr.take(2048).read_to_string(&mut s);
            let _ = err.send(s);
        });
        thread::spawn(move || {
            // The profile can exceed pipe capacity. Keep its write within the
            // handshake deadline even when the host never starts reading.
            if writeln!(input, "{q}").is_err() || ready.send(input).is_err() {
                return;
            }
            let mut b = [0; 32];
            if stdout.read_exact(&mut b[..4]).is_err() || tx.send(b).is_err() {
                return;
            }
            while stdout.read_exact(&mut b).is_ok() && tx.send(b).is_ok() {}
        });
        let mut v = Self {
            child,
            input: None,
            response,
            errors,
            flags: 0,
            first: true,
            buffer: Vec::with_capacity(1052),
        };
        let hello = v.receive(4500)?;
        if hello[1..4] != [1, 66, 84] || hello[0] > 7 {
            return Err("OTD handshake".into());
        }
        v.input = Some(writer.try_recv().map_err(|_| "Host input")?);
        v.flags = hello[0];
        Ok(v)
    }
    fn receive(&self, ms: u64) -> Result<[u8; 32]> {
        self.response
            .recv_timeout(Duration::from_millis(ms))
            .map_err(|e| {
                let detail = self
                    .errors
                    .recv_timeout(Duration::from_millis(10))
                    .unwrap_or_default();
                format!("OTD host: {e} {detail}")
            })
    }
    pub fn output(&self) -> bool {
        self.flags & 4 != 0
    }
    pub fn post(&self) -> bool {
        self.flags & 2 != 0
    }
    pub fn pre(&self) -> bool {
        self.flags & 1 != 0
    }
    pub fn step(
        &mut self,
        op: u8,
        x: f64,
        y: f64,
        p: Pen,
        raw: &[u8],
    ) -> Result<Option<(f64, f64, Pen)>> {
        if raw.len() > 1024 {
            return Err("OTD report size".into());
        }
        let b = &mut self.buffer;
        b.clear();
        b.push(op);
        let (tx, ty) = p.tilt.unwrap_or_default();
        for v in [
            (x as f32).to_bits(),
            (y as f32).to_bits(),
            p.pressure,
            p.buttons,
            tx as u32,
            ty as u32,
        ] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        b.push(p.eraser as u8);
        b.extend_from_slice(&(raw.len() as u16).to_le_bytes());
        b.extend_from_slice(raw);
        self.input
            .as_mut()
            .unwrap()
            .write_all(b)
            .map_err(|e| e.to_string())?;
        let r = self.receive(if self.first { 1000 } else { 32 })?;
        self.first = false;
        let n = |i: usize| u32::from_le_bytes(r[i..i + 4].try_into().unwrap());
        if n(0) == 0 {
            return Ok(None);
        }
        let (x, y) = (f32::from_bits(n(4)) as f64, f32::from_bits(n(8)) as f64);
        if n(0) != 1 || !x.is_finite() || !y.is_finite() || x.abs() > 1e8 || y.abs() > 1e8 {
            return Err("OTD response range".into());
        }
        let tx = f32::from_bits(n(20));
        let ty = f32::from_bits(n(24));
        if !tx.is_finite() || !ty.is_finite() || n(28) > 3 {
            return Err("OTD tilt/flags".into());
        }
        let tilt = (n(28) & 2 != 0 && (p.tilt.is_some() || tx != 0. || ty != 0.))
            .then(|| (tx.round() as i32, ty.round() as i32));
        Ok(Some((
            x,
            y,
            Pen {
                pressure: n(12),
                buttons: n(16),
                tilt,
                eraser: n(28) & 1 != 0,
                ..p
            },
        )))
    }
}
impl Drop for Bridge {
    fn drop(&mut self) {
        // EOF also shuts down the host when a failed plugin stopped reading.
        drop(self.input.take());
        let start = Instant::now();
        while start.elapsed() < Duration::from_millis(150) {
            if self.child.try_wait().ok().flatten().is_some() {
                return;
            }
            thread::sleep(Duration::from_millis(3));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unresponsive_host_cannot_block_profile_write() {
        let shell = PathBuf::from(std::env::var_os("SystemRoot").unwrap())
            .join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
        let child = Command::new(shell)
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "Start-Sleep -Seconds 12",
            ])
            .creation_flags(0x08000000)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let start = Instant::now();
        assert!(Bridge::connect(child, Value::String("x".repeat(256 * 1024))).is_err());
        assert!(start.elapsed() < Duration::from_secs(9));
    }
    #[test]
    fn signed_pack_digest() {
        assert_eq!(
            hash(b"abc").unwrap(),
            "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD"
        );
    }
    #[test]
    fn original_dll_when_provisioned() {
        let Some(folder) = std::env::var_os("TABBI_OTD_LAB") else {
            return;
        };
        let root = Path::new(&folder);
        let id = "6FD61F84A0857FE9D835CF21C328193C06A392C934DB9F9758FC86697DCE3190";
        let m = crate::catalog::catalog()
            .into_iter()
            .find(|m| m.name == "Wacom CTL-472")
            .unwrap();
        for (class, settings, count) in [
            (
                "OpenTabletDriver.Plugin.NoiseReduction",
                json!({"Samples":4}),
                2048,
            ),
            (
                "TabletDriverFilters.Hawku.Smoothing",
                json!({"Latency":2.0,"Frequency":500}),
                32,
            ),
        ] {
            let child =
                spawn_at(&root.join("Tabbi.Service.exe"), root, &root.join("data")).unwrap();
            let q = json!({"op":"run","tablet":m,"extensions":[{"id":id,"type":class,"settings":settings}]});
            let mut b = Bridge::connect(child, q).unwrap();
            assert!(b.pre() && !b.post() && !b.output());
            let mut times = vec![];
            let mut valid = 0;
            for i in 0..count {
                let t = Instant::now();
                let x = 1000. + (i % 8) as f64;
                let result = b
                    .step(
                        1,
                        x,
                        1500.,
                        Pen {
                            pressure: 50,
                            buttons: 2,
                            tilt: Some((-4, 7)),
                            eraser: true,
                            ..Default::default()
                        },
                        &[2, 192, 0, 0, 0, 0, 50, 0, 0, 0],
                    )
                    .unwrap();
                times.push(t.elapsed().as_nanos());
                if let Some((a, y, w)) = result {
                    assert!(
                        (999.0..=1008.0).contains(&a)
                            && (y - 1500.).abs() < 0.1
                            && w.pressure == 50,
                        "{a} {y} {w:?}"
                    );
                    assert_eq!((w.buttons, w.tilt, w.eraser), (2, Some((-4, 7)), true));
                    valid += 1;
                }
            }
            assert!(valid >= count - 2);
            times.sort();
            eprintln!(
                "{class} {valid}/{count} p50={} p95={} ns",
                times[count / 2],
                times[count * 95 / 100]
            );
            b.step(3, 0., 0., Pen::default(), &[2, 128]).unwrap();
        }
    }
}
