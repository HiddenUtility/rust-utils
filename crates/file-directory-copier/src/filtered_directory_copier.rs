//! Copy or move a directory with regex-based exclusions.

use std::path::PathBuf;

use crate::FilteredDirectoryOptions;
use crate::sync;

/// Recursively copies or moves a directory, excluding files and directories
/// whose names match configured regular expressions.
///
/// Exclusion patterns are compiled when they are configured, so the copy
/// itself never pays a regex compilation cost. Symbolic links are matched as
/// single entries against the file exclusion patterns and are never
/// followed.
#[derive(Debug, Clone)]
pub struct FilteredDirectoryCopier {
    dir_path: PathBuf,
    dest_path: PathBuf,
    options: FilteredDirectoryOptions,
}

impl FilteredDirectoryCopier {
    /// Creates a new `FilteredDirectoryCopier` with default (empty) options.
    pub fn new(dir_path: PathBuf, dest_path: PathBuf) -> Self {
        Self::new_with(dir_path, dest_path, FilteredDirectoryOptions::new())
    }

    /// Creates a new `FilteredDirectoryCopier` with the given options.
    pub fn new_with(
        dir_path: PathBuf,
        dest_path: PathBuf,
        options: FilteredDirectoryOptions,
    ) -> Self {
        Self {
            dir_path,
            dest_path,
            options,
        }
    }

    /// Appends a file-name exclusion pattern and returns the updated copier.
    ///
    /// Returns an error with [`std::io::ErrorKind::InvalidInput`] when the
    /// pattern is not a valid regular expression. Existing exclusions are
    /// preserved.
    pub fn exclude_file(self, pattern: &str) -> std::io::Result<Self> {
        Ok(Self {
            options: self.options.add_exclude_file(pattern)?,
            ..self
        })
    }

    /// Appends a directory-name exclusion pattern and returns the updated copier.
    ///
    /// Returns an error with [`std::io::ErrorKind::InvalidInput`] when the
    /// pattern is not a valid regular expression. Existing exclusions are
    /// preserved.
    pub fn exclude_dir(self, pattern: &str) -> std::io::Result<Self> {
        Ok(Self {
            options: self.options.add_exclude_dir(pattern)?,
            ..self
        })
    }

    /// Copies the directory tree according to the exclusions, keeping the source.
    pub fn copy(&self) -> std::io::Result<()> {
        sync::copy_directory(
            &self.dir_path,
            &self.dest_path,
            self.options.file_patterns(),
            self.options.dir_patterns(),
        )
    }

    /// Copies the directory tree according to the exclusions and removes the
    /// source directory afterwards.
    pub fn move_dir(&self) -> std::io::Result<()> {
        sync::move_directory(
            &self.dir_path,
            &self.dest_path,
            self.options.file_patterns(),
            self.options.dir_patterns(),
        )
    }
}
