//! Recursively copy or move a directory.

use std::path::PathBuf;

use crate::sync;

/// Recursively copies or moves a directory tree.
///
/// Subdirectories, empty directories and symbolic links are preserved.
/// Symbolic links are copied as links and never followed, which prevents
/// infinite recursion caused by link cycles.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DirectoryCopier {
    dir_path: PathBuf,
    dest_path: PathBuf,
}

impl DirectoryCopier {
    /// Creates a new `DirectoryCopier`.
    ///
    /// # Arguments
    ///
    /// * `dir_path` - Path of the source directory.
    /// * `dest_path` - Full path of the copied directory. Its parent is
    ///   created recursively when it does not exist.
    pub fn new(dir_path: PathBuf, dest_path: PathBuf) -> Self {
        Self {
            dir_path,
            dest_path,
        }
    }

    /// Copies the directory tree, leaving the source directory in place.
    ///
    /// The copy is staged to a temporary directory and committed to the
    /// destination only after the copy fully succeeds.
    ///
    /// # Errors
    ///
    /// Returns an error when the source is missing, contains a special
    /// file, the destination cannot be created, or the destination is the
    /// same as, or located inside, the source. A failed copy never removes
    /// the source directory.
    pub fn copy(&self) -> std::io::Result<()> {
        sync::copy_directory(&self.dir_path, &self.dest_path, &[], &[])
    }

    /// Copies the directory tree and removes the source directory afterwards.
    ///
    /// If removing the source directory fails, an error is returned and the
    /// copied destination is kept.
    pub fn move_dir(&self) -> std::io::Result<()> {
        sync::move_directory(&self.dir_path, &self.dest_path, &[], &[])
    }
}
