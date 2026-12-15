use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=../../assets/icon.ico");
    embed_resource::compile("app.rc", embed_resource::NONE).manifest_optional().unwrap();

    let payload = std::env::var("VIAL_PAYLOAD").map(PathBuf::from).unwrap_or_else(|_| {
        PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../target/release/vial-app.exe")
    });
    let payload = payload.canonicalize().unwrap_or_else(|_| panic!("payload {} not found: run `cargo build -p vial-app --release` first, or set VIAL_PAYLOAD", payload.display()));
    println!("cargo:rustc-env=VIAL_PAYLOAD_PATH={}", payload.display());
    println!("cargo:rerun-if-env-changed=VIAL_PAYLOAD");
    println!("cargo:rerun-if-changed={}", payload.display());
}
