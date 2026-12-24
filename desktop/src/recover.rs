//! The copies of changed documents, to bring them back after a crash, a power cut or a kill. The page
//! says when one is to be made and when it goes (web/page/recover.js). They are in the state folder, for
//! the user alone:
//!
//! - `unsaved/RUN/lock`, which the program that made the folder holds for as long as it lives;
//! - `unsaved/RUN/1.wn`, a document as Save would have written it;
//! - `unsaved/RUN/1.json`, what it is called and which file it was saved in: `About`;
//! - `unsaved/RUN/1.tried`, while a page begins to show it: found by the next one, it may be this document
//!   that ended the page.

use std::cell::{Cell, RefCell};
use std::fs::{self, DirBuilder, File, OpenOptions, TryLockError};
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, UNIX_EPOCH};

use gtk::glib;
use serde::{Deserialize, Serialize};

use crate::files::{Stamp, new_beside, why};

/// What is known of a copy. Fields may be added; what else changes takes another `format`, which the
/// page counts.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct About {
    pub format: u32,
    #[serde(default = "untitled")]
    pub name: String,
    #[serde(default)]
    pub file: Option<Original>,
}

fn untitled() -> String {
    "Untitled".into()
}

/// The file a document was saved in, and how it was then.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Original {
    address: String,
    size: u64,
    changed: (i64, i64),
}

impl Original {
    pub fn new(path: &Path, stamp: Option<Stamp>) -> Option<Self> {
        let (size, changed) = stamp?.state();
        Some(Self { address: glib::filename_to_uri(path, None).ok()?.into(), size, changed })
    }

    pub fn path(&self) -> Option<PathBuf> {
        Some(glib::filename_from_uri(&self.address).ok()?.0)
    }

    /// Whether nobody has changed it since.
    pub fn is_the_same(&self) -> bool {
        let now = self.path().and_then(|path| Stamp::of(&path));
        now.is_some_and(|now| now.state() == (self.size, self.changed))
    }
}

/// The folder of one run of the program.
struct Run {
    folder: PathBuf,
    next: AtomicUsize,
    _lock: File,
}

const LOCK: &str = "lock";

impl Run {
    /// Takes a folder whose program is gone; `None` while it is there.
    fn take(folder: PathBuf) -> io::Result<Option<Self>> {
        let lock = private().create(true).truncate(false).open(folder.join(LOCK))?;
        match lock.try_lock() {
            Ok(()) => Ok(Some(Self { folder, next: AtomicUsize::new(1), _lock: lock })),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(error)) => Err(error),
        }
    }

    fn names(&self) -> Vec<String> {
        let entries = fs::read_dir(&self.folder).into_iter().flatten().flatten();
        entries.filter_map(|entry| entry.file_name().into_string().ok()).filter(|name| name != LOCK).collect()
    }
}

impl Drop for Run {
    /// The folder goes with the last copy. What was left alone stays, for another time.
    fn drop(&mut self) {
        if self.names().is_empty() {
            let _ = fs::remove_file(self.folder.join(LOCK));
            let _ = fs::remove_dir(&self.folder);
        }
    }
}

fn private() -> OpenOptions {
    let mut options = OpenOptions::new();
    options.write(true).mode(0o600);
    options
}

/// The copy of one document.
pub struct Copy {
    run: Arc<Run>,
    number: usize,
    about: Mutex<Option<About>>,
    gone: AtomicBool,
}

impl Copy {
    fn new(run: Arc<Run>, number: usize, about: Option<About>) -> Arc<Self> {
        Arc::new(Self { run, number, about: Mutex::new(about), gone: AtomicBool::new(false) })
    }

    pub fn path(&self) -> PathBuf {
        self.run.folder.join(format!("{}.wn", self.number))
    }

    fn about_path(&self) -> PathBuf {
        self.path().with_extension("json")
    }

    fn tried_path(&self) -> PathBuf {
        self.path().with_extension("tried")
    }

    pub fn tried(&self) -> bool {
        self.tried_path().exists()
    }

    pub fn trying(&self, now: bool) {
        let _ = if now {
            private().create(true).truncate(false).open(self.tried_path()).map(drop)
        } else {
            fs::remove_file(self.tried_path())
        };
    }

    /// What was kept of it; `None` where that cannot be read, as when another version has written it.
    pub fn about(&self) -> Option<About> {
        self.about.lock().ok()?.clone()
    }

    /// When it was made, since 1970.
    pub fn made(&self) -> Option<Duration> {
        fs::metadata(self.path()).ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok()
    }

    /// Writes it anew. It takes as long as the disk needs, so not where the windows are drawn.
    pub fn write(&self, about: About, bytes: &[u8]) -> io::Result<()> {
        let mut known = self.about.lock().map_err(|_| io::ErrorKind::Other)?;
        if known.as_ref() != Some(&about) {
            put(&self.about_path(), &serde_json::to_vec(&about)?)?;
            *known = Some(about);
        }
        let done = put(&self.path(), bytes);
        // It may have been given up meanwhile.
        if self.gone.load(Ordering::SeqCst) {
            self.remove();
        }
        done
    }

    /// The document was saved or given up.
    pub fn forget(&self) {
        self.gone.store(true, Ordering::SeqCst);
        self.remove();
    }

    fn remove(&self) {
        for path in [self.path(), self.about_path(), self.tried_path()] {
            let _ = fs::remove_file(path);
        }
    }

    /// Whether its file has just this: then the program ended between saving and forgetting.
    fn is_saved(&self) -> bool {
        let file = self.about().and_then(|about| about.file?.path()).and_then(|path| fs::read(path).ok());
        file.is_some() && file == fs::read(self.path()).ok()
    }
}

/// Puts a file in the place of another, whole or not at all, as after a power cut.
fn put(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let folder = path.parent().ok_or(io::ErrorKind::NotFound)?;
    let (mut file, beside) = new_beside(folder, true)?;
    let done = file.write_all(bytes).and_then(|()| file.sync_all()).and_then(|()| fs::rename(&beside, path));
    if done.is_err() {
        let _ = fs::remove_file(&beside);
        return done;
    }
    let _ = File::open(folder).and_then(|folder| folder.sync_all());
    Ok(())
}

/// The copies of this run, and those of the runs before it.
pub struct Copies {
    folder: PathBuf,
    run: RefCell<Weak<Run>>,
    looked: Cell<bool>,
    /// What went wrong was said once.
    told: AtomicBool,
}

impl Copies {
    pub fn new(folder: PathBuf) -> Self {
        Self { folder, run: RefCell::default(), looked: Cell::default(), told: AtomicBool::default() }
    }

    /// Keeps others from making or taking a folder of a run for the moment.
    fn alone(&self) -> io::Result<File> {
        DirBuilder::new().recursive(true).mode(0o700).create(&self.folder)?;
        let lock = private().create(true).truncate(false).open(self.folder.join(LOCK))?;
        lock.lock()?;
        Ok(lock)
    }

    /// A place for the copy of another document.
    pub fn place(&self) -> io::Result<Arc<Copy>> {
        let mut own = self.run.borrow_mut();
        let run = match own.upgrade() {
            Some(run) => run,
            None => {
                let run = Arc::new(self.start()?);
                *own = Arc::downgrade(&run);
                run
            }
        };
        let number = run.next.fetch_add(1, Ordering::Relaxed);
        Ok(Copy::new(run, number, None))
    }

    fn start(&self) -> io::Result<Run> {
        let _alone = self.alone()?;
        for number in 0.. {
            let folder = self.folder.join(format!("{}-{number}", std::process::id()));
            match DirBuilder::new().mode(0o700).create(&folder) {
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
                Ok(()) => return Run::take(folder)?.ok_or(io::ErrorKind::WouldBlock.into()),
            }
        }
        unreachable!("there is always another number")
    }

    /// What programs left behind that are gone, the oldest first. It looks once.
    pub fn left(&self) -> Vec<Arc<Copy>> {
        // Most of the time there is nothing, and then nothing is made either.
        if self.looked.replace(true) || !self.folder.is_dir() {
            return Vec::new();
        }
        let mut left = self.look().unwrap_or_else(|error| {
            self.tell(&error);
            Vec::new()
        });
        left.sort_by_key(|copy| copy.made());
        left
    }

    fn look(&self) -> io::Result<Vec<Arc<Copy>>> {
        let _alone = self.alone()?;
        let mut left = Vec::new();
        for folder in
            fs::read_dir(&self.folder)?.flatten().map(|entry| entry.path()).filter(|path| path.is_dir())
        {
            let Ok(Some(run)) = Run::take(folder) else { continue };
            let run = Arc::new(run);
            for name in run.names() {
                let path = run.folder.join(&name);
                let number = path.file_stem().and_then(|stem| stem.to_str()?.parse().ok());
                match (path.extension().and_then(|end| end.to_str()), number) {
                    (Some("wn"), Some(number)) => {
                        let about = fs::read(path.with_extension("json")).ok();
                        let about = about.and_then(|about| serde_json::from_slice(&about).ok());
                        let copy = Copy::new(run.clone(), number, about);
                        if copy.is_saved() { copy.forget() } else { left.push(copy) }
                    }
                    // Of a copy that never came, or was not whole yet.
                    (Some("json" | "tried"), Some(_)) if !path.with_extension("wn").exists() => {
                        drop(fs::remove_file(path))
                    }
                    _ if name.starts_with(".writethen-") => drop(fs::remove_file(path)),
                    _ => {}
                }
            }
        }
        Ok(left)
    }

    /// It is no use to disturb the user, who can do nothing about it and works on as before.
    pub fn tell(&self, error: &io::Error) {
        if !self.told.swap(true, Ordering::Relaxed) {
            eprintln!("writethen: no copies are kept of what is not saved: {}", why(error));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::MetadataExt;

    struct Folder(PathBuf);
    impl Folder {
        fn new(name: &str) -> Self {
            let folder = std::env::temp_dir().join(format!("writethen-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&folder);
            fs::create_dir(&folder).unwrap();
            Self(folder)
        }
    }
    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn about(name: &str, file: Option<Original>) -> About {
        About { format: 1, name: name.into(), file }
    }
    /// The folders of the runs.
    fn runs(folder: &Path) -> usize {
        fs::read_dir(folder).unwrap().filter(|entry| entry.as_ref().unwrap().path().is_dir()).count()
    }
    /// As a kill does: the lock is given back, the files stay.
    fn killed(copies: Copies, held: Vec<Arc<Copy>>) {
        drop((copies, held));
    }

    #[test]
    fn a_copy_outlives_its_program() {
        let folder = Folder::new("outlives");
        let unsaved = folder.0.join("state/unsaved");
        let copies = Copies::new(unsaved.clone());
        assert!(copies.left().is_empty() && !unsaved.exists());
        let (one, two) = (copies.place().unwrap(), copies.place().unwrap());
        one.write(about("One", None), b"first").unwrap();
        one.write(about("One", None), b"later").unwrap();
        two.write(about("Two", None), b"second").unwrap();
        for path in [unsaved.clone(), one.run.folder.clone()] {
            assert_eq!(fs::metadata(&path).unwrap().mode() & 0o777, 0o700, "{path:?}");
        }
        for path in [one.path(), one.about_path(), one.run.folder.join(LOCK)] {
            assert_eq!(fs::metadata(&path).unwrap().mode() & 0o777, 0o600, "{path:?}");
        }

        // Another program leaves them alone while this one lives.
        let other = Copies::new(unsaved.clone());
        assert!(other.left().is_empty());
        two.forget();
        killed(copies, vec![one, two]);
        let next = Copies::new(unsaved.clone());
        let left = next.left();
        let [one] = &left[..] else { panic!("{}", left.len()) };
        assert_eq!(one.about(), Some(about("One", None)));
        assert_eq!(fs::read(one.path()).unwrap(), b"later");
        assert!(next.left().is_empty());
        // It is the next program's now, also after its own end.
        assert!(Copies::new(unsaved.clone()).left().is_empty());
        killed(next, left);
        let last = Copies::new(unsaved.clone());
        let left = last.left();
        assert_eq!(left.len(), 1);
        // A page that stopped while it showed it.
        assert!(!left[0].tried());
        left[0].trying(true);
        assert!(left[0].tried());
        left[0].forget();
        drop(left);
        assert_eq!(runs(&unsaved), 0);
    }

    #[test]
    fn a_late_copy_does_not_come_back() {
        let folder = Folder::new("late");
        let copies = Copies::new(folder.0.join("unsaved"));
        let copy = copies.place().unwrap();
        copy.write(about("One", None), b"one").unwrap();
        copy.forget();
        copy.write(about("Two", None), b"two").unwrap();
        assert!(copy.run.names().is_empty());
        drop(copy);
        assert_eq!(runs(&folder.0.join("unsaved")), 0);
    }

    #[test]
    fn the_file_it_was_saved_in() {
        let folder = Folder::new("original");
        let letter = folder.0.join("a letter é.wn");
        fs::write(&letter, "saved").unwrap();
        let file = Original::new(&letter, Stamp::of(&letter)).unwrap();
        assert_eq!(file.path().as_deref(), Some(&*letter));
        assert!(file.is_the_same());
        let unsaved = folder.0.join("unsaved");
        let copies = Copies::new(unsaved.clone());
        let copy = copies.place().unwrap();
        copy.write(about("a letter é.wn", Some(file.clone())), b"changed").unwrap();
        killed(copies, vec![copy]);
        // The program was killed after it saved, before it could forget the copy.
        fs::write(&letter, "changed").unwrap();
        assert!(!file.is_the_same());
        assert!(Copies::new(unsaved.clone()).left().is_empty());
        assert_eq!(runs(&unsaved), 0);
        fs::remove_file(&letter).unwrap();
        assert!(!file.is_the_same());
    }

    #[test]
    fn what_is_not_known_is_left_alone() {
        let folder = Folder::new("strange");
        let run = folder.0.join("unsaved/1-0");
        fs::create_dir_all(&run).unwrap();
        for (name, text) in [
            ("1.wn", "later"),
            ("1.json", r#"{"format":2,"title":"Plan"}"#),
            ("2.wn", "broken"),
            ("2.json", "{"),
            ("3.json", "{}"),
            (".writethen-1-0", "half"),
            ("notes", "?"),
        ] {
            fs::write(run.join(name), text).unwrap();
        }
        let copies = Copies::new(folder.0.join("unsaved"));
        let mut left: Vec<_> = copies.left().iter().map(|copy| (copy.number, copy.about())).collect();
        left.sort_by_key(|(number, _)| *number);
        assert_eq!(left, [(1, Some(About { format: 2, name: "Untitled".into(), file: None })), (2, None)]);
        let mut names: Vec<_> = fs::read_dir(&run).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        names.sort();
        assert_eq!(names, ["1.json", "1.wn", "2.json", "2.wn", "lock", "notes"]);
    }
}
