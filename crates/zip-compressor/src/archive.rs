//! Common ZIP archive creation shared by all compressors.

use std::io;
use std::path::Path;

pub(crate) fn create_zip(
    output: &Path,
    compression_level: u32,
    build: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    let _ = (output, compression_level);
    build()?;
    Err(io::Error::new(io::ErrorKind::Unsupported, "not implemented"))
}
