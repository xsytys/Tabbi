//! Independent, offline CMS-signed database overlays. Trust is established
//! at build time. Local development builds accept a manually provisioned certificate.
use super::{Model, catalog, custom};
use crate::Result;
use serde::Deserialize;
use std::{
    fs,
    io::{Read, Write},
    path::Path,
};
use windows_sys::Win32::Security::Cryptography::*;
const MAX: usize = 4 * 1024 * 1024;
const ACTIVE: &str = "catalog.p7m";
const BACKUP: &str = "catalog.bak";
fn read(path: &Path, max: usize) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    fs::File::open(path)
        .and_then(|f| f.take(max as u64 + 1).read_to_end(&mut bytes))
        .map_err(|e| format!("{} · {e}", path.display()))?;
    if bytes.is_empty() || bytes.len() > max {
        return Err("catalog size".into());
    }
    Ok(bytes)
}
pub(crate) fn verify(blob: &[u8], pin: &[u8]) -> Result<Vec<u8>> {
    let options = CRYPT_VERIFY_MESSAGE_PARA {
        cbSize: size_of::<CRYPT_VERIFY_MESSAGE_PARA>() as u32,
        dwMsgAndCertEncodingType: X509_ASN_ENCODING | PKCS_7_ASN_ENCODING,
        ..Default::default()
    };
    let mut signer = std::ptr::null_mut();
    let mut content = vec![0; blob.len()];
    let mut size = content.len() as u32;
    // SAFETY: bounded input, output and certificate context remain live throughout
    // verification. No signer callback or certificate supplied by the payload is trusted.
    unsafe {
        if CryptVerifyMessageSignature(
            &options,
            0,
            blob.as_ptr(),
            blob.len() as u32,
            content.as_mut_ptr(),
            &mut size,
            &mut signer,
        ) == 0
            || signer.is_null()
        {
            return Err("catalog signature".into());
        }
        let trusted = (*signer).cbCertEncoded as usize == pin.len()
            && !(*signer).pbCertEncoded.is_null()
            && std::slice::from_raw_parts((*signer).pbCertEncoded, pin.len()) == pin;
        CertFreeCertificateContext(signer);
        if !trusted {
            return Err("catalog publisher".into());
        }
    }
    content.truncate(size as usize);
    Ok(content)
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Bundle {
    format: String,
    revision: u64,
    models: Vec<serde_json::Value>,
}
pub const PUBLISHER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/publisher.der"));
pub fn publisher(dir: &Path) -> Result<Vec<u8>> {
    if PUBLISHER.is_empty() {
        read(&dir.join("publisher.cer"), 65536)
    } else {
        Ok(PUBLISHER.to_vec())
    }
}
fn decode(dir: &Path, bytes: &[u8]) -> Result<(u64, Vec<Model>)> {
    let cert = publisher(dir)?;
    let bundle: Bundle =
        serde_json::from_slice(&verify(bytes, &cert)?).map_err(|e| e.to_string())?;
    if bundle.format != "Tabbi.catalog.1"
        || bundle.revision == 0
        || !(1..=512).contains(&bundle.models.len())
    {
        return Err("catalog format".into());
    }
    let mut db = catalog();
    let mut names = std::collections::HashSet::new();
    for raw in bundle.models {
        let model = custom(&raw.to_string())?;
        if !names.insert(model.name.to_lowercase()) {
            return Err("duplicate model".into());
        }
        if let Some(old) = db
            .iter_mut()
            .find(|m| m.name.eq_ignore_ascii_case(&model.name))
        {
            if old.ids().any(|id| {
                !id.feature_init_report.is_empty()
                    || !id.output_init_report.is_empty()
                    || !id.initialization_strings.is_empty()
            }) {
                return Err("cannot replace built-in initialization".into());
            }
            *old = model;
        } else {
            db.push(model)
        }
    }
    Ok((bundle.revision, db))
}
fn replace(path: &Path, data: &[u8]) -> Result<()> {
    let tmp = path.with_extension("pending");
    let mut f = fs::File::create(&tmp).map_err(|e| e.to_string())?;
    f.write_all(data)
        .and_then(|_| f.sync_all())
        .map_err(|e| e.to_string())?;
    drop(f);
    fs::rename(tmp, path).map_err(|e| e.to_string())
}
pub fn load(dir: &Path) -> (Vec<Model>, Option<String>) {
    let active = dir.join(ACTIVE);
    if !active.exists() {
        return (catalog(), None);
    }
    match read(&active, MAX).and_then(|b| decode(dir, &b)) {
        Ok((n, db)) => (db, Some(format!("catalog #{n}"))),
        Err(e) => match read(&dir.join(BACKUP), MAX).and_then(|b| decode(dir, &b)) {
            Ok((n, db)) => (db, Some(format!("{e} · catalog.bak #{n}"))),
            Err(_) => (catalog(), Some(format!("{e} · embedded catalog"))),
        },
    }
}
pub fn install(dir: &Path, file: &Path) -> Result<u64> {
    let bytes = read(file, MAX)?;
    let (version, _) = decode(dir, &bytes)?;
    let active = dir.join(ACTIVE);
    let backup = dir.join(BACKUP);
    if let Ok(old) = read(&active, MAX)
        && let Ok((current, _)) = decode(dir, &old)
    {
        if current >= version {
            return Err("catalog revision".into());
        }
        replace(&backup, &old)?;
    } else if let Ok(old) = read(&backup, MAX)
        && let Ok((current, _)) = decode(dir, &old)
        && current >= version
    {
        return Err("catalog revision".into());
    }
    replace(&active, &bytes)?;
    Ok(version)
}
pub fn rollback(dir: &Path) -> Result<u64> {
    let active = dir.join(ACTIVE);
    let backup = dir.join(BACKUP);
    if backup.exists() {
        let bytes = read(&backup, MAX)?;
        let (version, _) = decode(dir, &bytes)?;
        replace(&active, &bytes)?;
        fs::remove_file(backup).map_err(|e| e.to_string())?;
        return Ok(version);
    }
    fs::rename(active, dir.join("catalog.inactive")).map_err(|e| e.to_string())?;
    Ok(0)
}
