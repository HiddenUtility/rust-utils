//! Copy or move a single file.

use std::path::PathBuf;

use crate::asynchronous;

/// Copies or moves a single file into a destination directory.
///
/// The destination file keeps the same file name as the source file.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FileCopier {
    file_path: PathBuf,
    dir_path: PathBuf,
}

impl FileCopier {
    /// Creates a new `FileCopier`.
    ///
    /// # Arguments
    ///
    /// * `file_path` - Path of the file to copy or move.
    /// * `dir_path` - Destination directory. It is created recursively when
    ///   it does not exist.
    pub fn new(file_path: PathBuf, dir_path: PathBuf) -> Self {
        Self {
            file_path,
            dir_path,
        }
    }

    /// Asynchronously copies the file, leaving the source file in place.
    ///
    /// The copy is staged to a temporary file first and renamed to the final
    /// destination only after the copy fully succeeds. A Tokio runtime is
    /// required to await this method.
    ///
    /// # Errors
    ///
    /// Returns an error when the source file is missing, is a special file,
    /// the destination cannot be created, or the source and destination are
    /// the same path. A failed copy never removes the source file.
    pub async fn copy_async(&self) -> std::io::Result<()> {
        asynchronous::copy_file(&self.file_path, &self.destination_file()).await
    }

    /// Asynchronously copies the file and removes the source file afterwards.
    ///
    /// If removing the source file fails, an error is returned and the
    /// destination file is kept.
    pub async fn move_file_async(&self) -> std::io::Result<()> {
        asynchronous::move_file(&self.file_path, &self.destination_file()).await
    }

    fn destination_file(&self) -> PathBuf {
        let file_name = self
            .file_path
            .file_name()
            .map(|name| name.to_os_string())
            .unwrap_or_default();
        self.dir_path.join(file_name)
    }
}
