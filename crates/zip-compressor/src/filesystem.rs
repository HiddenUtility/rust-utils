//! Filesystem operations: path validation, temporary files, and replacement.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::error;

/// Returns the temporary staging path for the given output path.
pub(crate) fn temp_path(output: &Path) -> PathBuf {
    let mut name = output.as_os_str().to_os_string();
    name.push(std::ffi::OsStr::new(".temp"));
    PathBuf::from(name)
}

/// Removes a pre-existing temporary file before compression starts.
pub(crate) fn remove_temp(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error::wrap(error, "remove temporary ZIP file", path)),
    }
}

/// Replaces `existing` with the finished `new` file using a backup protocol
/// so the previous contents survive a failed replacement as much as possible.
pub(crate) fn replace(new: &Path, existing: &Path) -> io::Result<()> {
    if !existing.exists() {
        return fs::rename(new, existing).map_err(|error| {
            error::wrap(error, "move ZIP file to its final location", existing)
        });
    }

    let backup = backup_path(existing);
    fs::rename(existing, &backup)
        .map_err(|error| error::wrap(error, "back up existing ZIP file", existing))?;

    match fs::rename(new, existing) {
        Ok(()) => fs::remove_file(&backup).map_err(|error| {
            error::wrap(error, "remove ZIP backup file", &backup)
        }),
        Err(error) => {
            if let Err(restore_error) = fs::rename(&backup, existing) {
                return Err(io::Error::new(
                    restore_error.kind(),
                    format!(
                        "Failed to replace `{}` and to restore the backup `{}`: {restore_error}",
                        existing.display(),
                        backup.display()
                    ),
                ));
            }
            Err(error::wrap(error, "replace existing ZIP file", existing))
        }
    }
}

fn backup_path(existing: &Path) -> PathBuf {
    let mut name = existing.as_os_str().to_os_string();
    name.push(std::ffi::OsStr::new(".backup"));
    PathBuf::from(name)
}

/// Validates that `path` exists, is a regular file, and is not a symlink.
pub(crate) fn validate_regular_file(path: &Path) -> io::Result<()> {
    let file_type = fs::symlink_metadata(path)
        .map_err(|error| error::wrap(error, "stat source file", path))?
        .file_type();
    if file_type.is_symlink() {
        return Err(error::invalid_input(format!(
            "Source file `{}` must not be a symbolic link",
            path.display()
        )));
    }
    if !file_type.is_file() {
        return Err(error::invalid_input(format!(
            "Source path `{}` is not a regular file",
            path.display()
        )));
    }
    Ok(())
}

/// Validates that `path` exists, is a directory, and is not a symlink.
pub(crate) fn validate_directory(path: &Path) -> io::Result<()> {
    let file_type = fs::symlink_metadata(path)
        .map_err(|error| error::wrap(error, "stat source directory", path))?
        .file_type();
    if file_type.is_symlink() {
        return Err(error::invalid_input(format!(
            "Source directory `{}` must not be a symbolic link",
            path.display()
        )));
    }
    if !file_type.is_dir() {
        return Err(error::invalid_input(format!(
            "Source path `{}` is not a directory",
            path.display()
        )));
    }
    Ok(())
}

/// Validates that `output` is not a directory.
pub(crate) fn validate_output_not_directory(output: &Path) -> io::Result<()> {
    if let Ok(metadata) = fs::metadata(output) {
        if metadata.is_dir() {
            return Err(error::invalid_input(format!(
                "Output path `{}` is a directory; a file is required",
                output.display()
            )));
        }
    }
    Ok(())
}

/// Creates the parent directory of `output` recursively.
pub(crate) fn ensure_parent_dir(output: &Path) -> io::Result<()> {
    match output.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => fs::create_dir_all(parent)
            .map_err(|error| error::wrap(error, "create output directory", parent)),
        _ => Ok(()),
    }
}

/// Reports whether `output` is located inside the source directory `source`.
pub(crate) fn output_inside_source(source: &Path, output: &Path) -> io::Result<bool> {
    let source = source
        .canonicalize()
        .map_err(|error| error::wrap(error, "canonicalize source directory", source))?;
    let output = resolve_path(output)
        .map_err(|error| error::wrap(error, "resolve output path", output))?;
    Ok(output.starts_with(source))
}

/// Resolves `path` as far as possible using the deepest existing ancestor.
pub(crate) fn resolve_path(path: &Path) -> io::Result<PathBuf> {
    let mut suffix = Vec::new();
    let mut probe = path.to_path_buf();
    loop {
        if let Ok(base) = probe.canonicalize() {
            let mut resolved = base;
            for component in suffix.iter().rev() {
                resolved.push(component);
            }
            return Ok(resolved);
        }
        match probe.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => {
                if let Some(name) = probe.file_name() {
                    suffix.push(name.to_os_string());
                }
                probe = parent.to_path_buf();
            }
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("Failed to resolve path `{}`", path.display()),
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn test_temp_path_should_append_suffix() {
        assert_eq!(
            temp_path(Path::new("output/archive.zip")),
            PathBuf::from("output/archive.zip.temp")
        );
    }

    #[test]
    fn test_replace_should_move_new_over_existing() {
        let root = tempfile::tempdir().expect("tempdir");
        let existing = root.path().join("archive.zip");
        let new = root.path().join("archive.zip.temp");
        fs::write(&existing, b"old data").expect("write existing");
        fs::write(&new, b"new data").expect("write new");

        replace(&new, &existing).expect("replace should succeed");

        assert_eq!(fs::read(existing).expect("read existing"), b"new data");
        assert!(!new.exists());
        assert!(!root.path().join("archive.zip.backup").exists());
    }

    #[test]
    fn test_replace_should_create_file_when_missing() {
        let root = tempfile::tempdir().expect("tempdir");
        let existing = root.path().join("archive.zip");
        let new = root.path().join("archive.zip.temp");
        fs::write(&new, b"fresh").expect("write new");

        replace(&new, &existing).expect("replace should succeed");

        assert_eq!(fs::read(&existing).expect("read existing"), b"fresh");
    }

    #[test]
    fn test_output_inside_source_should_detect_nested_output() {
        let root = tempfile::tempdir().expect("tempdir");
        let source = root.path().join("data");
        fs::create_dir(&source).expect("create source");

        assert!(output_inside_source(&source, &root.path().join("data/archive.zip"))
            .expect("check should work"));
        assert!(!output_inside_source(&source, &root.path().join("other/archive.zip"))
            .expect("check should work"));
    }
}
