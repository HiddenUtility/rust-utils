//! Synchronous recursive directory copying and moving.

use std::fs;
use std::io;
use std::path::Path;

use regex::Regex;

use crate::error;
use crate::sync;

/// Recursively copies `source` to `dest`, skipping entries matched by
/// `file_patterns` and `dir_patterns`.
///
/// The whole tree is first copied into a temporary directory; any existing
/// destination is replaced only after the copy is complete. A symbolic link
/// source is copied as the link itself and never followed, which also
/// prevents infinite recursion on cyclic links.
pub(crate) fn copy_directory(
    source: &Path,
    dest: &Path,
    file_patterns: &[Regex],
    dir_patterns: &[Regex],
) -> io::Result<()> {
    let source_meta = fs::symlink_metadata(source)
        .map_err(|error| error::wrap(error, "open source directory", source))?;

    if sync::same_path(source, dest) {
        return Err(error::invalid_input(format!(
            "Source directory `{}` and destination directory `{}` are the same path",
            source.display(),
            dest.display()
        )));
    }
    if sync::is_within(source, dest) {
        return Err(error::invalid_input(format!(
            "Destination directory `{}` is inside source directory `{}`",
            dest.display(),
            source.display()
        )));
    }

    let dest_parent = dest.parent().ok_or_else(|| {
        error::invalid_input(format!(
            "Destination directory `{}` has no parent directory",
            dest.display()
        ))
    })?;
    fs::create_dir_all(dest_parent)
        .map_err(|error| error::wrap(error, "create destination directory", dest_parent))?;

    let file_type = source_meta.file_type();
    if file_type.is_symlink() {
        let target = fs::read_link(source)
            .map_err(|error| error::wrap(error, "read symlink target", source))?;
        let temp = sync::temp_file_path(dest);
        sync::remove_existing_temp(&temp, false)?;
        let result = sync::create_symlink(&target, &temp)
            .map_err(|error| error::wrap(error, "create symbolic link", &temp));
        if let Err(error) = result {
            return Err(sync::finalize_error(error, &temp, false));
        }
        return match sync::replace_with_backup(&temp, dest) {
            Ok(()) => Ok(()),
            Err(error) => Err(sync::finalize_error(error, &temp, false)),
        };
    }
    if !file_type.is_dir() {
        return Err(error::unsupported(source));
    }

    let temp = sync::temp_dir_path(dest);
    sync::remove_existing_temp(&temp, true)?;
    fs::create_dir(&temp)
        .map_err(|error| error::wrap(error, "create temporary directory", &temp))?;

    let result = copy_tree(source, &temp, file_patterns, dir_patterns);
    if let Err(error) = result {
        return Err(sync::finalize_error(error, &temp, true));
    }

    match sync::replace_with_backup(&temp, dest) {
        Ok(()) => Ok(()),
        Err(error) => Err(sync::finalize_error(error, &temp, true)),
    }
}

/// Copies `source` to `dest` and then recursively removes the source.
///
/// The source is removed only after the copy has fully succeeded, so a
/// failure to remove it never destroys the copied data.
pub(crate) fn move_directory(
    source: &Path,
    dest: &Path,
    file_patterns: &[Regex],
    dir_patterns: &[Regex],
) -> io::Result<()> {
    copy_directory(source, dest, file_patterns, dir_patterns)?;

    let file_type = fs::symlink_metadata(source)
        .map_err(|error| error::wrap(error, "read source metadata", source))?
        .file_type();
    if file_type.is_dir() {
        fs::remove_dir_all(source)
            .map_err(|error| error::wrap(error, "remove source directory", source))
    } else {
        fs::remove_file(source).map_err(|error| error::wrap(error, "remove source symlink", source))
    }
}

fn copy_tree(
    source_dir: &Path,
    dest_dir: &Path,
    file_patterns: &[Regex],
    dir_patterns: &[Regex],
) -> io::Result<()> {
    let entries = fs::read_dir(source_dir)
        .map_err(|error| error::wrap(error, "read source directory", source_dir))?;
    for entry in entries {
        let entry =
            entry.map_err(|error| error::wrap(error, "read source directory entry", source_dir))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let file_type = fs::symlink_metadata(entry.path())
            .map_err(|error| {
                error::wrap(error, "read source entry metadata", entry.path().as_path())
            })?
            .file_type();
        let target = dest_dir.join(&name);

        if file_type.is_symlink() {
            // A symlink is one entry: judged by file patterns, never followed.
            if file_patterns.iter().any(|pattern| pattern.is_match(&name)) {
                continue;
            }
            let link_target = fs::read_link(entry.path()).map_err(|error| {
                error::wrap(error, "read symlink target", entry.path().as_path())
            })?;
            sync::create_symlink(&link_target, &target)
                .map_err(|error| error::wrap(error, "create symbolic link", &target))?;
        } else if file_type.is_dir() {
            if dir_patterns.iter().any(|pattern| pattern.is_match(&name)) {
                // Excluded directory: its entire subtree is skipped.
                continue;
            }
            fs::create_dir(&target)
                .map_err(|error| error::wrap(error, "create destination directory", &target))?;
            copy_tree(entry.path().as_path(), &target, file_patterns, dir_patterns)?;
        } else if file_type.is_file() {
            if file_patterns.iter().any(|pattern| pattern.is_match(&name)) {
                continue;
            }
            let _ = fs::copy(entry.path().as_path(), &target)
                .map_err(|error| error::wrap(error, "copy file to destination", &target))?;
        } else {
            return Err(error::unsupported(entry.path().as_path()));
        }
    }
    Ok(())
}
