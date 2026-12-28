use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=../../assets/img/shade.ico");
    if !std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|o| o == "windows") {
        return;
    }
    let v = env!("CARGO_PKG_VERSION");
    let icon = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/img/shade.ico").display().to_string().replace('\\', "/");
    let t = include_str!("shade.rc").replace("VERSION_NOMBRE", &format!("{},0", v.replace('.', ","))).replace("VERSION_TEXTE", v).replace("ICONE", &icon);
    let rc = PathBuf::from(std::env::var("OUT_DIR").unwrap_or_default()).join("shade-complet.rc");
    if let Err(e) = std::fs::write(&rc, t) {
        println!("cargo:warning={e}");
    }
    if let Err(e) = embed_resource::compile_for(&rc, ["shade"], embed_resource::NONE).manifest_optional() {
        println!("cargo:warning={e}");
    }
}
