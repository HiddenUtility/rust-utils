//! ZIP compression of a directory tree.

use std::io;
use std::path::PathBuf;

/// Recursively compresses a directory into a ZIP archive.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DirectoryZipCompressor {
    dir_path: PathBuf,
    zip_path: PathBuf,
}

impl DirectoryZipCompressor {
    /// Creates a new `DirectoryZipCompressor`.
    pub fn new(dir_path: PathBuf, zip_path: PathBuf) -> Self {
        Self { dir_path, zip_path }
    }

    /// Compresses the directory, leaving the source directory in place.
    pub fn compress(&self) -> io::Result<()> {
        let _ = &self.dir_path;
        Err(io::Error::new(io::ErrorKind::Unsupported, "not implemented"))
    }

    /// Compresses the directory and removes it afterwards.
    pub fn compress_and_remove_source(&self) -> io::Result<()> {
        let _ = &self.dir_path;
        Err(io::Error::new(io::ErrorKind::Unsupported, "not implemented"))
    }
}
