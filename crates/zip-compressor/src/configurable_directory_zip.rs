//! ZIP compression of a directory with configurable options.

use std::io;
use std::path::PathBuf;

use crate::options::ZipOptions;

/// Recursively compresses a directory with a configurable compression level
/// and regex-based exclusions.
#[derive(Debug, Clone)]
pub struct ConfigurableDirectoryZipCompressor {
    dir_path: PathBuf,
    zip_path: PathBuf,
    options: ZipOptions,
}

impl ConfigurableDirectoryZipCompressor {
    /// Creates a new compressor with the default options.
    pub fn new(dir_path: PathBuf, zip_path: PathBuf) -> Self {
        Self {
            dir_path,
            zip_path,
            options: ZipOptions::default(),
        }
    }

    /// Creates a new compressor with the given options.
    pub fn new_with(dir_path: PathBuf, zip_path: PathBuf, options: ZipOptions) -> Self {
        Self {
            dir_path,
            zip_path,
            options,
        }
    }

    /// Sets the compression level and returns the updated compressor.
    ///
    /// Returns an error with [`std::io::ErrorKind::InvalidInput`] when the
    /// level is outside the 0-9 range.
    pub fn with_compression_level(self, level: u32) -> io::Result<Self> {
        let Self {
            dir_path,
            zip_path,
            options,
        } = self;
        Ok(Self {
            options: options.with_compression_level(level)?,
            dir_path,
            zip_path,
        })
    }

    /// Adds a file-name exclusion pattern and returns the updated compressor.
    ///
    /// Returns an error with [`std::io::ErrorKind::InvalidInput`] when the
    /// pattern is not a valid regular expression.
    pub fn with_exclude_file_pattern(self, pattern: impl Into<String>) -> io::Result<Self> {
        let Self {
            dir_path,
            zip_path,
            options,
        } = self;
        Ok(Self {
            options: options.with_exclude_file_pattern(pattern)?,
            dir_path,
            zip_path,
        })
    }

    /// Adds a directory-name exclusion pattern and returns the updated compressor.
    ///
    /// Returns an error with [`std::io::ErrorKind::InvalidInput`] when the
    /// pattern is not a valid regular expression.
    pub fn with_exclude_directory_pattern(
        self,
        pattern: impl Into<String>,
    ) -> io::Result<Self> {
        let Self {
            dir_path,
            zip_path,
            options,
        } = self;
        Ok(Self {
            options: options.with_exclude_directory_pattern(pattern)?,
            dir_path,
            zip_path,
        })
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
