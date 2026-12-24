//! Puts the web page into the program: the files of target/web, which web/build.sh makes, or of the
//! folder WRITETHEN_PAGE names. On Windows also what the system is to know of the program.

use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() {
    if env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|kind| kind == "msvc") {
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("windows/writethen.manifest");
        println!("cargo::rerun-if-changed={}", manifest.display());
        println!("cargo::rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo::rustc-link-arg=/MANIFESTINPUT:{}", manifest.display());
        #[cfg(windows)]
        known();
    }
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

/// The icon, and what Windows tells of the program where it shows its file or that it runs.
#[cfg(windows)]
fn known() {
    use winresource::{VersionInfo, WindowsResource};
    println!("cargo::rerun-if-env-changed=WRITETHEN_VERSION");
    println!("cargo::rerun-if-changed=windows/writethen.ico");
    let version = env::var("WRITETHEN_VERSION").unwrap_or_else(|_| env!("CARGO_PKG_VERSION").into());
    // "0.1, build 23" as four numbers of 16 bits.
    let parts = version.split(|c: char| !c.is_ascii_digit()).filter_map(|part| part.parse().ok());
    let number = parts.chain([0; 4]).take(4).fold(0, |number, part: u64| number << 16 | part & 0xffff);
    let mut about = WindowsResource::new();
    about.set_icon("windows/writethen.ico").set_language(0x409);
    for field in [VersionInfo::FILEVERSION, VersionInfo::PRODUCTVERSION] {
        about.set_version_info(field, number);
    }
    for (name, text) in [
        ("ProductName", "WriteThen"),
        ("FileDescription", "WriteThen"),
        ("OriginalFilename", "WriteThen.exe"),
        ("CompanyName", "WriteThen contributors"),
        ("LegalCopyright", "WriteThen contributors, Apache License 2.0"),
        ("FileVersion", &version),
        ("ProductVersion", &version),
    ] {
        about.set(name, text);
    }
    about.compile().expect("the resource compiler of the Windows SDK");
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
            let parts = path.strip_prefix(top).unwrap().iter().map(|part| part.to_str().unwrap());
            names.push(parts.collect::<Vec<_>>().join("/"));
        }
    }
}
