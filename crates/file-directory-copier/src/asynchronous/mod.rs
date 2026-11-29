//! Asynchronous core implementation shared by the public copier types.
//!
//! This module currently holds unimplemented stubs used to drive the test
//! suite red before the asynchronous implementation is completed.

pub(crate) mod directory;
pub(crate) mod file;

pub(crate) use directory::{copy_directory, move_directory};
pub(crate) use file::{copy_file, move_file};
