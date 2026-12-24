//! What Linux knows of a file beside its bytes: which file it is, who may read it, and how another one
//! takes its place.

use std::fs::{self, DirBuilder, File, Metadata, OpenOptions};
use std::io;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt, fchown};
use std::path::Path;

/// Two numbers that no other file has now.
pub fn identity(_: &Path, about: &Metadata) -> (u64, u64) {
    (about.dev(), about.ino())
}

/// When it was last changed: seconds since 1970, and the rest.
pub fn changed(about: &Metadata) -> (i64, i64) {
    (about.mtime(), about.mtime_nsec())
}

/// A file that is made with these is for its user alone.
pub fn private(options: &mut OpenOptions) -> &mut OpenOptions {
    options.mode(0o600)
}

/// The same for a folder.
pub fn private_folder(maker: &mut DirBuilder) -> &mut DirBuilder {
    maker.mode(0o700)
}

/// Puts a new file, which is written, in the place of another one, with its permissions. `before` is that
/// one, or nothing if there is none.
pub fn take_place(file: File, beside: &Path, path: &Path, before: Option<&Metadata>) -> io::Result<()> {
    if let Some(before) = before {
        keep_permissions(&file, before);
    }
    file.sync_all()?;
    fs::rename(beside, path)?;
    // The name too; not every file system can be asked for that.
    let _ = beside.parent().map(File::open).and_then(Result::ok).map(|folder| folder.sync_all());
    Ok(())
}

/// As far as the user may set them and the file system has them. Where the group cannot be kept,
/// another one does not get its rights.
fn keep_permissions(file: &File, before: &Metadata) {
    let (user, group) = (Some(before.uid()), Some(before.gid()));
    let same_group = fchown(file, user, group).or_else(|_| fchown(file, None, group)).is_ok();
    let mode = before.mode() & 0o7777;
    let _ = file.set_permissions(fs::Permissions::from_mode(if same_group { mode } else { mode & !0o070 }));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::{replace, tests::Folder, why};
    use std::os::unix::fs::symlink;

    fn mode(path: &Path) -> u32 {
        fs::metadata(path).unwrap().mode() & 0o7777
    }

    #[test]
    fn saving_keeps_the_permissions() {
        let folder = Folder::new("saving");
        let file = folder.0.join("letter.wn");
        replace(&file, b"one").unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o640)).unwrap();
        replace(&file, b"two").unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"two");
        assert_eq!(mode(&file), 0o640);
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
        fs::set_permissions(&folder.0, fs::Permissions::from_mode(0o700)).unwrap();
    }
}
