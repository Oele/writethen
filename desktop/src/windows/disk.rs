//! What Windows knows of a file beside its bytes: which file it is, and how another one takes its place.

use std::fs::{self, DirBuilder, File, Metadata, OpenOptions};
use std::io;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::os::windows::io::AsRawHandle;
use std::path::Path;

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION, FILE_FLAG_BACKUP_SEMANTICS, GetFileInformationByHandle,
    REPLACEFILE_IGNORE_ACL_ERRORS, REPLACEFILE_IGNORE_MERGE_ERRORS, ReplaceFileW,
};
use windows::core::HSTRING;

/// Windows counts in steps of 100 ns, from 1601.
pub const SECOND: u64 = 10_000_000;
pub const UNTIL_1970: u64 = 11_644_473_600;

/// Two numbers that no other file has now.
pub fn identity(path: &Path, _: &Metadata) -> (u64, u64) {
    let mut about = BY_HANDLE_FILE_INFORMATION::default();
    // Without access, which works for a folder too, and while another program has the file.
    let file = OpenOptions::new().access_mode(0).custom_flags(FILE_FLAG_BACKUP_SEMANTICS.0).open(path);
    // SAFETY: the file is open until it is told.
    let told = file.is_ok_and(|file| {
        unsafe { GetFileInformationByHandle(HANDLE(file.as_raw_handle()), &mut about) }.is_ok()
    });
    if !told {
        return (0, 0);
    }
    (
        about.dwVolumeSerialNumber.into(),
        u64::from(about.nFileIndexHigh) << 32 | u64::from(about.nFileIndexLow),
    )
}

/// When it was last changed: seconds since 1970, and the rest.
pub fn changed(about: &Metadata) -> (i64, i64) {
    let time = about.last_write_time();
    ((time / SECOND) as i64 - UNTIL_1970 as i64, (time % SECOND * 100) as i64)
}

/// A file or folder has the permissions of the folder that it is in, and the user's own folders are for
/// that user alone.
pub fn private(options: &mut OpenOptions) -> &mut OpenOptions {
    options
}

pub fn private_folder(maker: &mut DirBuilder) -> &mut DirBuilder {
    maker
}

/// Puts a new file, which is written, in the place of another one, with its permissions and what else
/// Windows keeps of it. `before` is that one, or nothing if there is none.
pub fn take_place(file: File, beside: &Path, path: &Path, before: Option<&Metadata>) -> io::Result<()> {
    file.sync_all()?;
    drop(file);
    if before.is_some() {
        let flags = REPLACEFILE_IGNORE_MERGE_ERRORS | REPLACEFILE_IGNORE_ACL_ERRORS;
        // SAFETY: with two names that are there as long as it takes.
        let done =
            unsafe { ReplaceFileW(&HSTRING::from(path), &HSTRING::from(beside), None, flags, None, None) };
        if done.is_ok() {
            return Ok(());
        }
        // Not every file system can do that.
    }
    fs::rename(beside, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::{Stamp, replace, tests::Folder, why};
    use windows::Win32::Foundation::ERROR_SHARING_VIOLATION;
    use windows::Win32::Storage::FileSystem::FILE_SHARE_READ;

    #[test]
    fn what_may_not_be_written_stays_as_it_was() {
        let folder = Folder::new("refused");
        let file = folder.0.join("letter.wn");
        fs::write(&file, "one").unwrap();
        let mut permissions = fs::metadata(&file).unwrap().permissions();
        permissions.set_readonly(true);
        fs::set_permissions(&file, permissions.clone()).unwrap();
        assert_eq!(why(&replace(&file, b"two").unwrap_err()), "Access is denied");
        assert_eq!(fs::read(&file).unwrap(), b"one");
        assert_eq!(folder.names(), ["letter.wn"]);
        #[expect(clippy::permissions_set_readonly_false, reason = "Windows has it for the file as a whole")]
        permissions.set_readonly(false);
        fs::set_permissions(&file, permissions).unwrap();
    }

    #[test]
    fn what_another_program_has_open_stays_as_it_was() {
        let folder = Folder::new("held");
        let file = folder.0.join("letter.docx");
        fs::write(&file, "one").unwrap();
        // As Word has a document that it shows: others may read it, and no more.
        let mut word = OpenOptions::new();
        let word = word.read(true).write(true).share_mode(FILE_SHARE_READ.0).open(&file).unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"one");
        let refused = replace(&file, b"two").unwrap_err();
        assert_eq!(refused.raw_os_error(), Some(ERROR_SHARING_VIOLATION.0 as i32), "{refused}");
        assert_eq!(fs::read(&file).unwrap(), b"one");
        assert_eq!(folder.names(), ["letter.docx"]);
        drop(word);
        replace(&file, b"two").unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"two");
    }

    #[test]
    fn a_file_keeps_when_it_was_made() {
        let folder = Folder::new("made");
        let file = folder.0.join("letter.wn");
        replace(&file, b"one").unwrap();
        let made = fs::metadata(&file).unwrap().creation_time();
        std::thread::sleep(std::time::Duration::from_millis(50));
        replace(&file, b"two").unwrap();
        assert_eq!(fs::metadata(&file).unwrap().creation_time(), made);
        let (stamp, other) = (Stamp::of(&file).unwrap(), folder.0.join("other.wn"));
        fs::write(&other, "two").unwrap();
        assert!(stamp.same_file(&folder.0.join("LETTER.WN")) && !stamp.same_file(&other));
        // A folder too.
        assert!(Stamp::of(&folder.0).unwrap().same_file(&folder.0.join(".")));
    }
}
