//! The computer's files: which of them the page may read and write, and how a document is saved so
//! that it is never lost.

use std::ffi::OsStr;
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt, fchown};
use std::path::{Path, PathBuf};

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

/// What went wrong, without the number Rust puts behind it.
pub fn why(error: &io::Error) -> String {
    let text = error.to_string();
    text.split(" (os error").next().unwrap_or(&text).to_owned()
}

/// The state of a file when it was read or written here: another one says that some other program
/// has changed it since.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stamp(u64, u64, u64, i64, i64);

impl Stamp {
    /// `None` if there is no such file.
    pub fn of(path: &Path) -> Option<Self> {
        let about = fs::metadata(path).ok()?;
        Some(Self(about.dev(), about.ino(), about.size(), about.mtime(), about.mtime_nsec()))
    }

    /// Its size and when it was last changed, which stay when the computer starts again.
    pub fn state(&self) -> (u64, (i64, i64)) {
        (self.2, (self.3, self.4))
    }

    /// Whether a path leads to the same file.
    pub fn same_file(&self, path: &Path) -> bool {
        Self::of(path).is_some_and(|other| (other.0, other.1) == (self.0, self.1))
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
    let folder = path.parent().filter(|folder| !folder.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let (mut file, beside) = new_beside(folder, before.is_some())?;
    let done = (|| {
        file.write_all(bytes)?;
        if let Some(before) = &before {
            keep_permissions(&file, before);
        }
        file.sync_all()?;
        fs::rename(&beside, path)
    })();
    if done.is_err() {
        let _ = fs::remove_file(&beside);
        return done;
    }
    // The name too; not every file system can be asked for that.
    let _ = File::open(folder).and_then(|folder| folder.sync_all());
    Ok(())
}

/// A new file in `folder`: for its user alone while it is `private`.
pub fn new_beside(folder: &Path, private: bool) -> io::Result<(File, PathBuf)> {
    let mut number = 0;
    loop {
        let path = folder.join(format!(".writethen-{}-{number}", std::process::id()));
        let mode = if private { 0o600 } else { 0o666 };
        match OpenOptions::new().write(true).create_new(true).mode(mode).open(&path) {
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => number += 1,
            made => return made.map(|file| (file, path)),
        }
    }
}

/// As far as the user may set them and the file system has them. Where the group cannot be kept,
/// another one does not get its rights.
fn keep_permissions(file: &File, before: &Metadata) {
    let (user, group) = (Some(before.uid()), Some(before.gid()));
    let same_group = fchown(file, user, group).or_else(|_| fchown(file, None, group)).is_ok();
    let mode = before.mode() & 0o7777;
    let _ = file.set_permissions(fs::Permissions::from_mode(if same_group { mode } else { mode & !0o070 }));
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
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    /// A folder of the test's own, which goes with it.
    struct Folder(PathBuf);
    impl Folder {
        fn new(name: &str) -> Self {
            let folder = std::env::temp_dir().join(format!("writethen-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&folder);
            fs::create_dir(&folder).unwrap();
            Self(folder)
        }
        fn names(&self) -> Vec<String> {
            let mut names: Vec<_> =
                fs::read_dir(&self.0).unwrap().map(|entry| name(&entry.unwrap().path())).collect();
            names.sort();
            names
        }
    }
    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o700));
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn mode(path: &Path) -> u32 {
        fs::metadata(path).unwrap().mode() & 0o7777
    }

    #[test]
    fn saving_keeps_the_permissions_and_leaves_nothing_behind() {
        let folder = Folder::new("saving");
        let file = folder.0.join("letter.wn");
        replace(&file, b"one").unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o640)).unwrap();
        let before = Stamp::of(&file);
        replace(&file, b"two").unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"two");
        assert_eq!(mode(&file), 0o640);
        assert_ne!(Stamp::of(&file), before);
        assert_eq!(folder.names(), ["letter.wn"]);
    }

    #[test]
    fn a_link_stays_a_link() {
        let folder = Folder::new("link");
        let (file, link) = (folder.0.join("letter.wn"), folder.0.join("link.wn"));
        fs::write(&file, "one").unwrap();
        symlink("letter.wn", &link).unwrap();
        replace(&link, b"two").unwrap();
        assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
        assert_eq!(fs::read(&file).unwrap(), b"two");
    }

    #[test]
    fn what_may_not_be_written_stays_as_it_was() {
        // The superuser may write everywhere.
        if fs::metadata("/proc/self").unwrap().uid() == 0 {
            return;
        }
        let folder = Folder::new("refused");
        let file = folder.0.join("letter.wn");
        fs::write(&file, "one").unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o444)).unwrap();
        assert_eq!(why(&replace(&file, b"two").unwrap_err()), "Permission denied");
        fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
        fs::set_permissions(&folder.0, fs::Permissions::from_mode(0o500)).unwrap();
        assert_eq!(why(&replace(&file, b"two").unwrap_err()), "Permission denied");
        assert_eq!(why(&replace(&folder.0.join("new.wn"), b"two").unwrap_err()), "Permission denied");
        assert_eq!(fs::read(&file).unwrap(), b"one");
        assert_eq!(folder.names(), ["letter.wn"]);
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
        assert_eq!(files.read(missing).unwrap_err(), "“gone.wn” cannot be read: No such file or directory.");
        assert!(files.read(7).is_err());
    }
}
