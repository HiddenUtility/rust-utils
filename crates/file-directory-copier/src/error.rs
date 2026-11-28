//! Internal helpers for building descriptive `std::io` errors.
//!
//! This crate deliberately uses `std::io::Result<T>` as its public error
//! type, so every helper here produces a standard I/O error whose message
//! states the failed operation and the affected path.

use std::io;
use std::path::Path;

/// Wraps `error` so the message also states the failed `action` and the
/// affected `path`, while preserving the original [`std::io::ErrorKind`].
pub(crate) fn wrap(error: io::Error, action: &str, path: &Path) -> io::Error {
    let message = format!("Failed to {action} `{}`: {error}", path.display());
    io::Error::new(error.kind(), message)
}

/// Builds an error for invalid caller input.
pub(crate) fn invalid_input(message: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

/// Builds an error for an unsupported file type (socket, FIFO, ...).
pub(crate) fn unsupported(path: &Path) -> io::Error {
    io::Error::new(
        io::ErrorKind::Unsupported,
        format!("Unsupported file type: {}", path.display()),
    )
}

/// Builds the error returned when an exclusion regex cannot be compiled.
pub(crate) fn invalid_regex(pattern: &str, error: &regex::Error) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        format!("Invalid exclusion regex `{pattern}`: {error}"),
    )
}
