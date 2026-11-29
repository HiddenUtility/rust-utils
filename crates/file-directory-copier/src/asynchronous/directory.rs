//! Asynchronous recursive directory copying and moving.

use std::io;
use std::path::Path;

use regex::Regex;

/// Recursively copies `source` to `dest` asynchronously. Unimplemented stub.
pub(crate) async fn copy_directory(
    source: &Path,
    dest: &Path,
    file_patterns: &[Regex],
    dir_patterns: &[Regex],
) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "copy_directory is not implemented yet",
    ))
}

/// Copies `source` to `dest` and removes the source. Unimplemented stub.
pub(crate) async fn move_directory(
    source: &Path,
    dest: &Path,
    file_patterns: &[Regex],
    dir_patterns: &[Regex],
) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "move_directory is not implemented yet",
    ))
}
