//! Synchronous ZIP compression of files and directories.
//!
//! This crate provides three compressors:
//!
//! - [`FileZipCompressor`]: compresses a single file.
//! - [`DirectoryZipCompressor`]: recursively compresses a directory.
//! - [`ConfigurableDirectoryZipCompressor`]: directory compression with
//!   adjustable compression level and regex-based exclusions.
//!
//! Archives are written to a temporary file and moved to the final output
//! path only after they are fully finished, so existing output data is
//! preserved when a failure occurs.

pub mod configurable_directory_zip;
pub mod directory_zip;
pub mod file_zip;
pub mod options;

pub(crate) mod archive;
pub(crate) mod error;
pub(crate) mod filesystem;

pub use configurable_directory_zip::ConfigurableDirectoryZipCompressor;
pub use directory_zip::DirectoryZipCompressor;
pub use file_zip::FileZipCompressor;
pub use options::ZipOptions;
