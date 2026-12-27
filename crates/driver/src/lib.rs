#![deny(unsafe_op_in_unsafe_fn)]
#[cfg(not(all(target_os = "windows", target_arch = "x86_64")))]
compile_error!("Tabbi requires Windows x86-64");
pub mod bridge;
pub mod catalog;
pub mod config;
pub mod journal;
pub mod maintenance;
pub mod metrics;
pub mod migration;
pub type Result<T> = std::result::Result<T, String>;
// Runtime feature detection, with scalar fallback. Only used for files and maintenance.
static STANDARD: std::sync::LazyLock<base64::engine::Simd> = std::sync::LazyLock::new(|| {
    base64::engine::Simd::standard(base64::engine::general_purpose::PAD)
});

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
pub fn error() -> String {
    std::io::Error::last_os_error().to_string()
}
/// Bound user-controlled input on the same handle used for the read.
pub fn read_limited(path: impl AsRef<std::path::Path>, limit: usize) -> Result<Vec<u8>> {
    use std::io::Read;
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    file.take((limit as u64).saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > limit {
        return Err(format!("File exceeds {limit} bytes"));
    }
    Ok(bytes)
}
pub fn data_dir() -> std::path::PathBuf {
    let root = std::env::current_exe()
        .expect("exe")
        .parent()
        .unwrap()
        .to_path_buf();
    if root.join("portable.flag").is_file() {
        root.join("data")
    } else {
        std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").expect("LOCALAPPDATA"))
            .join("Tabbi")
    }
}

pub mod daemon;
pub mod hid;
pub mod ipc;
mod output;
pub mod pipeline;
pub mod platform;
