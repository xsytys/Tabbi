use std::{env, fs, path::Path};
fn gather(dir: &Path, items: &mut Vec<serde_json::Value>) {
    let mut files: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    files.sort();
    for path in files {
        if path.is_dir() {
            gather(&path, items)
        } else if path.extension().is_some_and(|s| s == "json") {
            let text = fs::read_to_string(&path).unwrap();
            items.push(serde_json::from_str(text.trim_start_matches('\u{feff}')).unwrap());
        }
    }
}
fn main() {
    let certificate = Path::new("../../build/publisher.cer");
    println!("cargo:rerun-if-changed=../../build/publisher.cer");
    let pin = if certificate.exists() {
        fs::read(certificate).unwrap()
    } else {
        vec![]
    };
    fs::write(
        Path::new(&env::var_os("OUT_DIR").unwrap()).join("publisher.der"),
        pin,
    )
    .unwrap();
    let service = Path::new("../../build/service/SHA256");
    println!("cargo:rerun-if-changed={}", service.display());
    let digest = fs::read_to_string(service).unwrap_or_default();
    println!("cargo:rustc-env=TABBI_SERVICE_SHA256={}", digest.trim());
    let slim = Path::new("../../build/net10/SHA256");
    println!("cargo:rerun-if-changed={}", slim.display());
    println!(
        "cargo:rustc-env=TABBI_NET_SHA256={}",
        fs::read_to_string(slim).unwrap_or_default().trim()
    );
    let path = Path::new("../../devices");
    println!("cargo:rerun-if-changed={}", path.display());
    let mut models = Vec::new();
    gather(path, &mut models);
    fs::write(
        Path::new(&env::var_os("OUT_DIR").unwrap()).join("catalog.json"),
        serde_json::to_vec(&models).unwrap(),
    )
    .unwrap();
}
