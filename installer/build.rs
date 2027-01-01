use std::path::{Path,PathBuf};
fn main(){
 if std::env::var("CARGO_CFG_TARGET_OS").as_deref()==Ok("windows"){
 resources(Path::new("res"),&PathBuf::from(std::env::var("OUT_DIR").unwrap()));
 }
}
fn resources(res: &Path, out_dir: &Path) {
    for f in ["truekeys.rc", "truekeys.manifest", "truekeys.ico"] {
        println!("cargo:rerun-if-changed={}", res.join(f).display());
    }
    let ver = std::env::var("CARGO_PKG_VERSION").unwrap();
    let parts: Vec<u16> = ver.split(['.', '-', '+']).take(3).map(|p| p.parse().unwrap_or(0)).collect();
    let (major, minor, patch) = (parts[0], parts.get(1).copied().unwrap_or(0), parts.get(2).copied().unwrap_or(0));
    // Resource-script strings: forward slashes need no escaping; no `\\?\` verbatim prefix.
    let path = |p: PathBuf| p.canonicalize().unwrap().display().to_string().trim_start_matches(r"\\?\").replace('\\', "/");
    let manifest = std::fs::read_to_string(res.join("truekeys.manifest"))
        .unwrap()
        .replace("@VER4@", &format!("{major}.{minor}.{patch}.0"));
    let manifest_out = out_dir.join("truekeys.manifest");
    std::fs::write(&manifest_out, manifest).unwrap();
    let rc = std::fs::read_to_string(res.join("truekeys.rc"))
        .unwrap()
        .replace("@ICON@", &path(res.join("truekeys.ico")))
        .replace("@MANIFEST@", &path(manifest_out))
        .replace("@VER_COMMAS@", &format!("{major}, {minor}, {patch}"))
        .replace("@VER@", &ver);
    let rc_out = out_dir.join("truekeys.rc");
    std::fs::write(&rc_out, rc).unwrap();
    embed_resource::compile(&rc_out, embed_resource::NONE).manifest_required().unwrap();
}
