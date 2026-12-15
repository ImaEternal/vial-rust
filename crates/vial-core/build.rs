use std::{env, fs, path::Path};

fn main() {
    let dir = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../profiles");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut files: Vec<_> = fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    files.sort();
    let mut out = String::from("pub const BUILTIN: &[&str] = &[\n");
    for f in files {
        out += &format!("    include_str!({:?}),\n", f.to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/"));
    }
    out += "];\n";
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("profiles.rs"), out).unwrap();
}
