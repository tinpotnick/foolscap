//! Packs the copy of the open index in `index/` into the app, so that the
//! lists it offers can be opened before the index has ever been reached
//! (SPEC.md §6.1).

use std::fmt::Write as _;
use std::path::Path;

fn gather(dir: &Path, under: &str, out: &mut Vec<(String, String)>) {
    let Ok(read) = std::fs::read_dir(dir) else { return };
    let mut found: Vec<_> = read.flatten().collect();
    found.sort_by_key(|e| e.file_name());
    for entry in found {
        let name = entry.file_name().to_string_lossy().to_string();
        let path = entry.path();
        if path.is_dir() {
            // Drafts are not lists yet, and tools are not lists at all.
            if under.is_empty() && (name == "drafts" || name == "tools") {
                continue;
            }
            gather(&path, &format!("{under}{name}/"), out);
        } else if name.ends_with(".opml") {
            out.push((format!("{under}{name}"), path.to_string_lossy().to_string()));
        }
    }
}

fn main() {
    let index = Path::new(env!("CARGO_MANIFEST_DIR")).join("../index");
    println!("cargo:rerun-if-changed={}", index.display());
    let mut files = Vec::new();
    gather(&index, "", &mut files);
    let mut code = String::from("pub const CARRIED: &[(&str, &str)] = &[\n");
    for (name, path) in files {
        println!("cargo:rerun-if-changed={path}");
        writeln!(code, "    ({name:?}, include_str!({path:?})),").unwrap();
    }
    code.push_str("];\n");
    std::fs::write(Path::new(&std::env::var("OUT_DIR").unwrap()).join("carried.rs"), code).unwrap();
}
