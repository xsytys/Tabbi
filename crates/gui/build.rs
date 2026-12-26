use std::{env, fs, path::Path, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=../../ui");
    println!("cargo:rerun-if-changed=tabbi.ico");
    let out = std::path::PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut langs = serde_json::Map::new();
    for code in [
        "en", "ru", "es", "fr", "de", "pt-BR", "zh-CN", "ja", "ko", "vi",
    ] {
        let s = fs::read_to_string(format!("../../ui/locales/{code}.json")).unwrap();
        let v: serde_json::Value = serde_json::from_str(&s).unwrap();
        langs.insert(code.into(), v);
    }
    for v in langs.values() {
        for k in langs["en"].as_object().unwrap().keys() {
            assert!(v[k].is_string(), "{k}");
        }
    }
    let i18n = serde_json::to_string(&langs)
        .unwrap()
        .replace('<', "\\u003c");
    let read = |name: &str| fs::read_to_string(Path::new("../../ui").join(name)).unwrap();
    let html = read("index.html")
        .replace("/*I18N*/", &i18n)
        .replace("/*STYLE*/", &read("style.css"))
        .replace(
            "/*APP*/",
            &format!(
                "const auditIndex={};const pluginIndex={};\n{}\n{}\n{}\n{}",
                read("audit.json").replace('<', "\\u003c"),
                read("catalog.json").replace('<', "\\u003c"),
                read("extensions.js"),
                read("tools.js"),
                read("workbench.js"),
                read("app.js")
            ),
        );
    fs::write(out.join("ui.html"), html).unwrap();
    for lang in langs.values_mut() {
        lang.as_object_mut()
            .unwrap()
            .retain(|k, _| k.starts_with("tray_"));
    }
    fs::write(out.join("langs.json"), serde_json::to_vec(&langs).unwrap()).unwrap();
    let index: serde_json::Value = serde_json::from_str(&read("catalog.json")).unwrap();
    let urls: Vec<_> = index["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| &m["url"])
        .collect();
    fs::write(out.join("sources.json"), serde_json::to_vec(&urls).unwrap()).unwrap();
    let input = out.join("tabbi.rc");
    let object = out.join("icon.o");
    fs::write(&input, "1 ICON \"tabbi.ico\"\n").unwrap();
    let status = Command::new("windres")
        .arg(&input)
        .arg("-O")
        .arg("coff")
        .arg("-o")
        .arg(&object)
        .status()
        .expect("MinGW windres");
    assert!(status.success());
    println!("cargo:rustc-link-arg={}", object.display());
}
