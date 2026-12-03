//! ZIP compression of a single file.

use std::io;
use std::path::{Path, PathBuf};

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

/// Returns the output path for compressing `file_path` into `dir_path`.
pub(crate) fn zip_output_path(file_path: &Path, dir_path: &Path) -> io::Result<PathBuf> {
    let _ = (file_path, dir_path);
    Err(io::Error::new(io::ErrorKind::Unsupported, "not implemented"))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn test_zip_output_path_should_replace_extension_with_zip() {
        let cases = [
            ("sample.txt", "sample.zip"),
            ("image.png", "image.zip"),
            ("archive.tar.gz", "archive.tar.zip"),
            ("README", "README.zip"),
        ];
        for (source, expected) in cases {
            let path = PathBuf::from("in").join(source);
            let output = zip_output_path(&path, &PathBuf::from("out"))
                .expect("naming should work");
            assert_eq!(output, PathBuf::from("out").join(expected), "source {source}");
        }
    }
}
