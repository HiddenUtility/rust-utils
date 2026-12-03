//! Filesystem operations: path validation, temporary files, and replacement.

use std::io;
use std::path::{Path, PathBuf};

/// Returns the temporary staging path for the given output path.
pub(crate) fn temp_path(output: &Path) -> PathBuf {
    let mut name = output.as_os_str().to_os_string();
    name.push(std::ffi::OsStr::new(".temp"));
    PathBuf::from(name)
}

/// Removes a pre-existing temporary file before compression starts.
pub(crate) fn remove_temp(path: &Path) -> io::Result<()> {
    let _ = path;
    Err(io::Error::new(io::ErrorKind::Unsupported, "not implemented"))
}

/// Replaces `existing` with the finished `new` file using a backup protocol.
pub(crate) fn replace(new: &Path, existing: &Path) -> io::Result<()> {
    let _ = (new, existing);
    Err(io::Error::new(io::ErrorKind::Unsupported, "not implemented"))
}

/// Validates that `path` exists, is a regular file, and is not a symlink.
pub(crate) fn validate_regular_file(path: &Path) -> io::Result<()> {
    let _ = path;
    Err(io::Error::new(io::ErrorKind::Unsupported, "not implemented"))
}

/// Validates that `path` exists, is a directory, and is not a symlink.
pub(crate) fn validate_directory(path: &Path) -> io::Result<()> {
    let _ = path;
    Err(io::Error::new(io::ErrorKind::Unsupported, "not implemented"))
}

/// Validates that `output` is not a directory.
pub(crate) fn validate_output_not_directory(output: &Path) -> io::Result<()> {
    let _ = output;
    Err(io::Error::new(io::ErrorKind::Unsupported, "not implemented"))
}

/// Creates the parent directory of `output` recursively.
pub(crate) fn ensure_parent_dir(output: &Path) -> io::Result<()> {
    let _ = output;
    Err(io::Error::new(io::ErrorKind::Unsupported, "not implemented"))
}

/// Reports whether `output` is located inside the source directory `source`.
pub(crate) fn output_inside_source(source: &Path, output: &Path) -> io::Result<bool> {
    let _ = (source, output);
    Err(io::Error::new(io::ErrorKind::Unsupported, "not implemented"))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn test_temp_path_should_append_suffix() {
        assert_eq!(temp_path(Path::new("output/archive.zip")), PathBuf::from("output/archive.zip.temp"));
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
