//! The computer's files: which of them the page may read and write, and how a document is saved so
//! that it is never lost.

use std::ffi::OsStr;
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::system::disk;

/// The files the user chose. The page knows them by number and never learns where they are.
#[derive(Default)]
pub struct Files(Vec<Given>);

enum Given {
    /// Where it is, and how it was when the page last read it.
    File(PathBuf, Option<Stamp>),
    /// A document that has no file yet, such as the letters of a merge.
    Held(Vec<u8>),
}

impl Files {
    pub fn add(&mut self, path: PathBuf) -> usize {
        let stamp = Stamp::of(&path);
        self.0.push(Given::File(path, stamp));
        self.0.len() - 1
    }

    pub fn hold(&mut self, bytes: Vec<u8>) -> usize {
        self.0.push(Given::Held(bytes));
        self.0.len() - 1
    }

    /// Where it is; `None` for a document without a file.
    pub fn path(&self, file: usize) -> Option<&Path> {
        match self.0.get(file)? {
            Given::File(path, _) => Some(path),
            Given::Held(_) => None,
        }
    }

    /// The same, with its state when it was read.
    pub fn read_as(&self, file: usize) -> Option<(PathBuf, Option<Stamp>)> {
        match self.0.get(file)? {
            Given::File(path, stamp) => Some((path.clone(), *stamp)),
            Given::Held(_) => None,
        }
    }

    pub fn read(&mut self, file: usize) -> Result<Vec<u8>, String> {
        match self.0.get_mut(file) {
            Some(Given::Held(bytes)) => Ok(bytes.clone()),
            Some(Given::File(path, stamp)) => {
                *stamp = Stamp::of(path);
                fs::read(&*path).map_err(|error| format!("“{}” cannot be read: {}.", name(path), why(&error)))
            }
            None => Err("There is no such file.".into()),
        }
    }
}

/// A file's name, as the user sees it.
pub fn name(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// Whether a file is in one of these folders, however deep.
pub fn is_in(path: &Path, folders: &[PathBuf]) -> bool {
    let plain = |path: &Path| fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
    let path = plain(path);
    folders.iter().any(|folder| folder.is_absolute() && path.starts_with(plain(folder)))
}

/// What went wrong, without the number Rust puts behind it, and to go on after it.
pub fn why(error: &io::Error) -> String {
    let text = error.to_string();
    text.split(" (os error").next().unwrap_or(&text).trim_end_matches('.').to_owned()
}

/// The state of a file when it was read or written here: another one says that some other program
/// has changed it since.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stamp(u64, u64, u64, i64, i64);

impl Stamp {
    /// `None` if there is no such file.
    pub fn of(path: &Path) -> Option<Self> {
        let about = fs::metadata(path).ok()?;
        let ((disk, file), (seconds, more)) = (disk::identity(path, &about), disk::changed(&about));
        Some(Self(disk, file, about.len(), seconds, more))
    }

    /// Its size and when it was last changed, which stay when the computer starts again.
    pub fn state(&self) -> (u64, (i64, i64)) {
        (self.2, (self.3, self.4))
    }

    /// Whether a path leads to the same file. Not every file system has numbers for its files: on some
    /// network and cloud drives in Windows each one has 0, and only the paths tell them apart.
    pub fn same_file(&self, path: &Path) -> bool {
        self.1 != 0 && Self::of(path).is_some_and(|other| (other.0, other.1) == (self.0, self.1))
    }
}

/// Writes a file whole or not at all: the bytes go into a new file beside it, which takes its place
/// once it is on the disk. A file that is there keeps its permissions, and a link stays a link.
pub fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let path = &path.canonicalize().unwrap_or_else(|_| path.to_owned());
    let before = match fs::metadata(path) {
        Ok(about) => Some(about),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };
    // A file that may not be changed is not replaced by another one either.
    if before.is_some() {
        OpenOptions::new().write(true).open(path)?;
    }
    put(path, bytes, before.is_some(), before.as_ref())
}

/// The same where it is known which file is there, `before`, if one is. The new one is for its user alone
/// if it is `private`, until it gets the permissions of that one.
pub fn put(path: &Path, bytes: &[u8], private: bool, before: Option<&Metadata>) -> io::Result<()> {
    let folder = path.parent().filter(|folder| !folder.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let (mut file, beside) = new_beside(folder, private)?;
    let done = file.write_all(bytes).and_then(|()| disk::take_place(file, &beside, path, before));
    // Where the old file is gone already the new one is all there is.
    if done.is_err() && (before.is_none() || path.exists()) {
        let _ = fs::remove_file(&beside);
    }
    done
}

/// A new file in `folder`: for its user alone while it is `private`.
fn new_beside(folder: &Path, private: bool) -> io::Result<(File, PathBuf)> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    if private {
        disk::private(&mut options);
    }
    let mut number = 0;
    loop {
        let path = folder.join(format!(".writethen-{}-{number}", std::process::id()));
        match options.open(&path) {
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => number += 1,
            made => return made.map(|file| (file, path)),
        }
    }
}

/// The document a letter calls `name`, beside the letter: WriteNow's names may say with colons where
/// it is, and leave out how it ends.
pub fn beside(letter: &Path, name: &str) -> Option<PathBuf> {
    let last = name
        .rsplit(':')
        .next()
        .filter(|last| !last.is_empty() && !last.contains('/') && !last.starts_with('.'))?;
    let folder = letter.parent()?;
    let exact = folder.join(last);
    if exact.is_file() {
        return Some(exact);
    }
    let same = |path: &PathBuf| {
        let stem = path.file_stem().and_then(OsStr::to_str);
        stem.is_some_and(|stem| stem.to_lowercase() == last.to_lowercase()) && path.is_file()
    };
    let mut found: Vec<_> =
        fs::read_dir(folder).ok()?.filter_map(|entry| Some(entry.ok()?.path())).filter(same).collect();
    found.sort();
    found.into_iter().next()
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A folder of the test's own, which goes with it.
    pub struct Folder(pub PathBuf);
    impl Folder {
        pub fn new(name: &str) -> Self {
            let folder = std::env::temp_dir().join(format!("writethen-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&folder);
            fs::create_dir(&folder).unwrap();
            Self(folder)
        }
        pub fn names(&self) -> Vec<String> {
            let mut names: Vec<_> =
                fs::read_dir(&self.0).unwrap().map(|entry| name(&entry.unwrap().path())).collect();
            names.sort();
            names
        }
    }
    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn saving_leaves_nothing_behind() {
        let folder = Folder::new("whole");
        let file = folder.0.join("letter.wn");
        replace(&file, b"one").unwrap();
        let before = Stamp::of(&file).unwrap();
        assert!(before.same_file(&file));
        // As on a drive where no file has a number.
        assert!(!Stamp(0, 0, before.2, before.3, before.4).same_file(&file));
        replace(&file, b"two!").unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"two!");
        assert_ne!(Stamp::of(&file), Some(before));
        assert_eq!(folder.names(), ["letter.wn"]);
        assert!(replace(&folder.0.join("none/letter.wn"), b"two").is_err());
    }

    #[test]
    fn what_is_in_a_folder() {
        let folder = Folder::new("in");
        let deep = folder.0.join("of a letter");
        fs::create_dir(&deep).unwrap();
        fs::write(deep.join("invitation.wn"), "").unwrap();
        let is_in = |path: &Path, other: &Path| is_in(path, &[other.to_owned()]);
        assert!(is_in(&deep.join("invitation.wn"), &folder.0));
        // One that has gone meanwhile too.
        assert!(is_in(Path::new("/there was/one.wn"), Path::new("/there was")) || cfg!(windows));
        assert!(!is_in(&folder.0, &deep) && !is_in(&deep.join("invitation.wn"), Path::new("")));
    }

    #[test]
    fn a_letter_finds_its_documents_beside_it() {
        let folder = Folder::new("beside");
        for file in ["letter.wn", "Clients.wn", "notes"] {
            fs::write(folder.0.join(file), "").unwrap();
        }
        let find = |called| beside(&folder.0.join("letter.wn"), called).map(|path| name(&path));
        assert_eq!(find("clients").as_deref(), Some("Clients.wn"));
        assert_eq!(find("My Disk:Letters:Clients").as_deref(), Some("Clients.wn"));
        assert_eq!(find("notes").as_deref(), Some("notes"));
        for nothing in ["others", "", "..", "../notes", "/etc/passwd"] {
            assert_eq!(find(nothing), None, "{nothing}");
        }
    }

    #[test]
    fn the_page_reads_only_what_it_was_given() {
        let folder = Folder::new("given");
        let mut files = Files::default();
        let held = files.hold(b"letters".to_vec());
        let missing = files.add(folder.0.join("gone.wn"));
        assert_eq!(files.read(held).unwrap(), b"letters");
        assert_eq!(files.path(held), None);
        let why = files.read(missing).unwrap_err();
        assert!(why.starts_with("“gone.wn” cannot be read: ") && why.ends_with('.'), "{why}");
        assert!(!why.ends_with("..") && !why.contains("os error"), "{why}");
        assert!(files.read(7).is_err());
    }
}
