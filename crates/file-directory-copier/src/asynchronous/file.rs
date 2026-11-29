//! Asynchronous single-file copying and moving.

use std::io;
use std::path::Path;

/// Copies `source` to `dest` asynchronously. Unimplemented stub.
pub(crate) async fn copy_file(source: &Path, dest: &Path) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "copy_file is not implemented yet",
    ))
}

/// Copies `source` to `dest` and removes the source. Unimplemented stub.
pub(crate) async fn move_file(source: &Path, dest: &Path) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "move_file is not implemented yet",
    ))
}
