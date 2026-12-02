//! Filesystem operations: path validation, temporary files, and replacement.

use std::path::Path;

pub(crate) fn temp_path(output: &Path) -> std::path::PathBuf {
    let mut name = output.as_os_str().to_os_string();
    name.push(std::ffi::OsStr::new(".temp"));
    std::path::PathBuf::from(name)
}
