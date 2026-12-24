//! Puts the web page into the program: the files of target/web, which web/build.sh makes, or of the
//! folder WRITETHEN_PAGE names.

use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() {
    println!("cargo::rerun-if-env-changed=WRITETHEN_PAGE");
    let folder = env::var_os("WRITETHEN_PAGE")
        .map_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/web"), PathBuf::from);
    let folder =
        folder.canonicalize().unwrap_or_else(|_| panic!("no page in {folder:?}: run web/build.sh first"));
    let mut files = Vec::new();
    list(&folder, &folder, &mut files);
    files.sort();
    assert!(files.iter().any(|name| name == "index.html"), "no page in {folder:?}: run web/build.sh first");
    let mut code = String::from("pub static FILES: &[(&str, &[u8])] = &[\n");
    for name in files {
        writeln!(code, "    ({name:?}, include_bytes!({:?})),", folder.join(&name)).unwrap();
    }
    code.push_str("];\n");
    fs::write(Path::new(&env::var_os("OUT_DIR").unwrap()).join("page.rs"), code).unwrap();
}

/// The names of the files below `folder`, as the page asks for them.
fn list(folder: &Path, top: &Path, names: &mut Vec<String>) {
    println!("cargo::rerun-if-changed={}", folder.display());
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            list(&path, top, names);
        } else {
            println!("cargo::rerun-if-changed={}", path.display());
            names.push(path.strip_prefix(top).unwrap().to_str().unwrap().to_owned());
        }
    }
}
