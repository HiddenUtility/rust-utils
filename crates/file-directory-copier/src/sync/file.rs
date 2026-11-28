//! Synchronous single-file copying and moving.

use std::fs;
use std::io;
use std::path::Path;

use crate::error;
use crate::sync;

/// Copies `source` to `dest`, keeping any existing destination in place
/// until the temporary copy is complete.
///
/// A symbolic link source is copied as the link itself; the link target is
/// never read. Special files (sockets, FIFOs, ...) are rejected.
pub(crate) fn copy_file(source: &Path, dest: &Path) -> io::Result<()> {
    let source_meta = fs::symlink_metadata(source)
        .map_err(|error| error::wrap(error, "open source file", source))?;

    if sync::same_path(source, dest) {
        return Err(error::invalid_input(format!(
            "Source file `{}` and destination file `{}` are the same path",
            source.display(),
            dest.display()
        )));
    }

    let dest_parent = dest.parent().ok_or_else(|| {
        error::invalid_input(format!(
            "Destination file `{}` has no parent directory",
            dest.display()
        ))
    })?;
    fs::create_dir_all(dest_parent)
        .map_err(|error| error::wrap(error, "create destination directory", dest_parent))?;

    let temp = sync::temp_file_path(dest);
    sync::remove_existing_temp(&temp, false)?;

    if let Err(error) = write_to_temp(source, source_meta.file_type(), &temp) {
        return Err(sync::finalize_error(error, &temp, false));
    }

    match sync::replace_with_backup(&temp, dest) {
        Ok(()) => Ok(()),
        Err(error) => Err(sync::finalize_error(error, &temp, false)),
    }
}

/// Copies `source` to `dest` and then removes the source.
///
/// The source is removed only after the copy has fully succeeded, so a
/// failure to remove the source never destroys the copied data. Removing a
/// symbolic link source removes the link itself.
pub(crate) fn move_file(source: &Path, dest: &Path) -> io::Result<()> {
    copy_file(source, dest)?;
    fs::remove_file(source).map_err(|error| error::wrap(error, "remove source file", source))
}

fn write_to_temp(source: &Path, file_type: fs::FileType, temp: &Path) -> io::Result<()> {
    if file_type.is_symlink() {
        let target = fs::read_link(source)
            .map_err(|error| error::wrap(error, "read symlink target", source))?;
        return sync::create_symlink(&target, temp)
            .map_err(|error| error::wrap(error, "create symbolic link", temp));
    }
    if file_type.is_file() {
        let _ = fs::copy(source, temp)
            .map_err(|error| error::wrap(error, "copy file to temporary path", temp))?;
        return Ok(());
    }
    Err(error::unsupported(source))
}
