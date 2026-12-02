//! ZIP compression of a single file.

use std::io;
use std::path::PathBuf;

/// Compresses a single file into a ZIP archive.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FileZipCompressor {
    file_path: PathBuf,
    dir_path: PathBuf,
}

impl FileZipCompressor {
    /// Creates a new `FileZipCompressor`.
    pub fn new(file_path: PathBuf, dir_path: PathBuf) -> Self {
        Self { file_path, dir_path }
    }

    /// Compresses the file, leaving the source file in place.
    pub fn compress(&self) -> io::Result<()> {
        let _ = &self.file_path;
        Err(io::Error::new(io::ErrorKind::Unsupported, "not implemented"))
    }

    /// Compresses the file and removes the source file afterwards.
    pub fn compress_and_remove_source(&self) -> io::Result<()> {
        let _ = &self.file_path;
        Err(io::Error::new(io::ErrorKind::Unsupported, "not implemented"))
    }
}
