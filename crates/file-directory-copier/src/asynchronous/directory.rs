//! Asynchronous recursive directory copying and moving.

use std::io;
use std::path::Path;

use regex::Regex;
use tokio::fs;

use crate::asynchronous;
use crate::error;

/// Recursively copies `source` to `dest`, skipping entries matched by
/// `file_patterns` and `dir_patterns`.
///
/// The whole tree is first copied into a temporary directory; any existing
/// destination is replaced only after the copy is complete. A symbolic link
/// source is copied as the link itself and never followed, which also
/// prevents infinite recursion on cyclic links.
pub(crate) async fn copy_directory(
    source: &Path,
    dest: &Path,
    file_patterns: &[Regex],
    dir_patterns: &[Regex],
) -> io::Result<()> {
    let source_meta = fs::symlink_metadata(source)
        .await
        .map_err(|error| error::wrap(error, "open source directory", source))?;

    if asynchronous::same_path(source, dest) {
        return Err(error::invalid_input(format!(
            "Source directory `{}` and destination directory `{}` are the same path",
            source.display(),
            dest.display()
        )));
    }
    if asynchronous::is_within(source, dest) {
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
        .await
        .map_err(|error| error::wrap(error, "create destination directory", dest_parent))?;

    let file_type = source_meta.file_type();
    if file_type.is_symlink() {
        let target = fs::read_link(source)
            .await
            .map_err(|error| error::wrap(error, "read symlink target", source))?;
        let temp = asynchronous::temp_file_path(dest);
        asynchronous::remove_existing_temp(&temp, false).await?;
        let result = asynchronous::create_symlink(&target, &temp)
            .map_err(|error| error::wrap(error, "create symbolic link", &temp));
        if let Err(error) = result {
            return Err(asynchronous::finalize_error(error, &temp, false).await);
        }
        return match asynchronous::replace_with_backup(&temp, dest).await {
            Ok(()) => Ok(()),
            Err(error) => Err(asynchronous::finalize_error(error, &temp, false).await),
        };
    }
    if !file_type.is_dir() {
        return Err(error::unsupported(source));
    }

    let temp = asynchronous::temp_dir_path(dest);
    asynchronous::remove_existing_temp(&temp, true).await?;
    fs::create_dir(&temp)
        .await
        .map_err(|error| error::wrap(error, "create temporary directory", &temp))?;

    let result = copy_tree(source, &temp, file_patterns, dir_patterns).await;
    if let Err(error) = result {
        return Err(asynchronous::finalize_error(error, &temp, true).await);
    }

    match asynchronous::replace_with_backup(&temp, dest).await {
        Ok(()) => Ok(()),
        Err(error) => Err(asynchronous::finalize_error(error, &temp, true).await),
    }
}

/// Copies `source` to `dest` and then recursively removes the source.
///
/// The source is removed only after the copy has fully succeeded, so a
/// failure to remove it never destroys the copied data.
pub(crate) async fn move_directory(
    source: &Path,
    dest: &Path,
    file_patterns: &[Regex],
    dir_patterns: &[Regex],
) -> io::Result<()> {
    copy_directory(source, dest, file_patterns, dir_patterns).await?;

    let file_type = fs::symlink_metadata(source)
        .await
        .map_err(|error| error::wrap(error, "read source metadata", source))?
        .file_type();
    if file_type.is_dir() {
        fs::remove_dir_all(source)
            .await
            .map_err(|error| error::wrap(error, "remove source directory", source))
    } else {
        fs::remove_file(source)
            .await
            .map_err(|error| error::wrap(error, "remove source symlink", source))
    }
}

async fn copy_tree(
    source_dir: &Path,
    dest_dir: &Path,
    file_patterns: &[Regex],
    dir_patterns: &[Regex],
) -> io::Result<()> {
    let mut entries = fs::read_dir(source_dir)
        .await
        .map_err(|error| error::wrap(error, "read source directory", source_dir))?;

    while let Some(entry) = entries
        .next_entry()
        .await
        .map_err(|error| error::wrap(error, "read source directory entry", source_dir))?
    {
        let name = entry.file_name().to_string_lossy().into_owned();
        let entry_path = entry.path();
        let file_type = fs::symlink_metadata(&entry_path)
            .await
            .map_err(|error| error::wrap(error, "read source entry metadata", &entry_path))?
            .file_type();
        let target = dest_dir.join(&name);

        if file_type.is_symlink() {
            // A symlink is one entry: judged by file patterns, never followed.
            if file_patterns.iter().any(|pattern| pattern.is_match(&name)) {
                continue;
            }
            let link_target = fs::read_link(&entry_path)
                .await
                .map_err(|error| error::wrap(error, "read symlink target", &entry_path))?;
            asynchronous::create_symlink(&link_target, &target)
                .map_err(|error| error::wrap(error, "create symbolic link", &target))?;
        } else if file_type.is_dir() {
            if dir_patterns.iter().any(|pattern| pattern.is_match(&name)) {
                // Excluded directory: its entire subtree is skipped.
                continue;
            }
            fs::create_dir(&target)
                .await
                .map_err(|error| error::wrap(error, "create destination directory", &target))?;
            Box::pin(copy_tree(&entry_path, &target, file_patterns, dir_patterns)).await?;
        } else if file_type.is_file() {
            if file_patterns.iter().any(|pattern| pattern.is_match(&name)) {
                continue;
            }
            let _ = fs::copy(&entry_path, &target)
                .await
                .map_err(|error| error::wrap(error, "copy file to destination", &target))?;
        } else {
            return Err(error::unsupported(&entry_path));
        }
    }
    Ok(())
}
