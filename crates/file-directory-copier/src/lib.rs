//! Safe, asynchronous copying and moving of files and directories.
//!
//! This crate provides three objects:
//!
//! - [`FileCopier`]: copies or moves a single file.
//! - [`DirectoryCopier`]: recursively copies or moves a directory.
//! - [`FilteredDirectoryCopier`]: directory copy/move with regex-based
//!   exclusions.
//!
//! All operations are asynchronous and run on a Tokio runtime. Copies are
//! staged through a temporary file or directory and committed to the
//! destination only after the copy has fully succeeded, so existing output
//! data is preserved as much as possible when a failure occurs.
//!
//! # Examples
//!
//! ```no_run
//! use std::path::PathBuf;
//!
//! use file_directory_copier::DirectoryCopier;
//!
//! #[tokio::main]
//! async fn main() -> std::io::Result<()> {
//!     DirectoryCopier::new(PathBuf::from("project"), PathBuf::from("backup/project"))
//!         .copy_async()
//!         .await?;
//!     Ok(())
//! }
//! ```

pub(crate) mod asynchronous;
pub mod directory_copier;
pub(crate) mod error;
pub mod file_copier;
pub mod filtered_directory_copier;
pub mod options;

pub use directory_copier::DirectoryCopier;
pub use file_copier::FileCopier;
pub use filtered_directory_copier::FilteredDirectoryCopier;
pub use options::FilteredDirectoryOptions;
