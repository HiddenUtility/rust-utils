//! Compression options shared by the directory compressors.

use regex::Regex;

use crate::error;

/// The maximum valid Deflate compression level.
const MAX_COMPRESSION_LEVEL: u32 = 9;

/// Settings for [`ConfigurableDirectoryZipCompressor`](crate::ConfigurableDirectoryZipCompressor).
///
/// Patterns are compiled when they are added and are matched against the
/// file name or directory name only (never the full path).
#[derive(Debug, Clone)]
pub struct ZipOptions {
    compression_level: u32,
    exclude_file_patterns: Vec<Regex>,
    exclude_directory_patterns: Vec<Regex>,
}

impl Default for ZipOptions {
    fn default() -> Self {
        Self {
            compression_level: 6,
            exclude_file_patterns: Vec::new(),
            exclude_directory_patterns: Vec::new(),
        }
    }
}

impl ZipOptions {
    /// Creates a new options set with the default values.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the compression level and returns the updated options.
    ///
    /// Returns an error with [`std::io::ErrorKind::InvalidInput`] when the
    /// level is outside the 0-9 range.
    pub fn with_compression_level(self, level: u32) -> std::io::Result<Self> {
        if level > MAX_COMPRESSION_LEVEL {
            return Err(error::invalid_input(format!(
                "Compression level {level} is out of range; expected a value between 0 and {MAX_COMPRESSION_LEVEL}"
            )));
        }
        Ok(Self {
            compression_level: level,
            ..self
        })
    }

    /// Adds a file-name exclusion pattern and returns the updated options.
    ///
    /// Returns an error with [`std::io::ErrorKind::InvalidInput`] when the
    /// pattern is not a valid regular expression.
    pub fn with_exclude_file_pattern(self, pattern: impl Into<String>) -> std::io::Result<Self> {
        let pattern = pattern.into();
        let regex = compile(&pattern)?;
        let mut patterns = self.exclude_file_patterns;
        patterns.push(regex);
        Ok(Self {
            exclude_file_patterns: patterns,
            ..self
        })
    }

    /// Adds a directory-name exclusion pattern and returns the updated options.
    ///
    /// Returns an error with [`std::io::ErrorKind::InvalidInput`] when the
    /// pattern is not a valid regular expression.
    pub fn with_exclude_directory_pattern(
        self,
        pattern: impl Into<String>,
    ) -> std::io::Result<Self> {
        let pattern = pattern.into();
        let regex = compile(&pattern)?;
        let mut patterns = self.exclude_directory_patterns;
        patterns.push(regex);
        Ok(Self {
            exclude_directory_patterns: patterns,
            ..self
        })
    }

    pub(crate) fn compression_level(&self) -> u32 {
        self.compression_level
    }

    pub(crate) fn file_patterns(&self) -> &[Regex] {
        &self.exclude_file_patterns
    }

    pub(crate) fn directory_patterns(&self) -> &[Regex] {
        &self.exclude_directory_patterns
    }
}

fn compile(pattern: &str) -> std::io::Result<Regex> {
    Regex::new(pattern).map_err(|error| error::invalid_regex(pattern, &error))
}

#[cfg(test)]
mod tests {
    use std::io::ErrorKind;

    use super::*;

    #[test]
    fn test_new_should_use_default_compression_level_6() {
        assert_eq!(ZipOptions::new().compression_level(), 6);
    }

    #[test]
    fn test_with_compression_level_should_accept_level_0() {
        let options = ZipOptions::new()
            .with_compression_level(0)
            .expect("level 0 is valid");
        assert_eq!(options.compression_level(), 0);
    }

    #[test]
    fn test_with_compression_level_should_accept_level_9() {
        let options = ZipOptions::new()
            .with_compression_level(9)
            .expect("level 9 is valid");
        assert_eq!(options.compression_level(), 9);
    }

    #[test]
    fn test_with_compression_level_should_reject_level_10() {
        let error = ZipOptions::new()
            .with_compression_level(10)
            .expect_err("level 10 must be rejected");
        assert_eq!(error.kind(), ErrorKind::InvalidInput);
    }

    #[test]
    fn test_with_exclude_file_pattern_should_append_pattern() {
        let options = ZipOptions::new()
            .with_exclude_file_pattern(r"\.log$")
            .expect("pattern should compile")
            .with_exclude_file_pattern(r"\.tmp$")
            .expect("pattern should compile");
        assert_eq!(options.file_patterns().len(), 2);
        assert!(options.directory_patterns().is_empty());
    }

    #[test]
    fn test_with_exclude_directory_pattern_should_append_pattern() {
        let options = ZipOptions::new()
            .with_exclude_directory_pattern(r"^cache$")
            .expect("pattern should compile");
        assert_eq!(options.directory_patterns().len(), 1);
        assert!(options.file_patterns().is_empty());
    }

    #[test]
    fn test_with_exclude_file_pattern_should_reject_invalid_regex() {
        let error = ZipOptions::new()
            .with_exclude_file_pattern(r"\.log$[")
            .expect_err("invalid regex must be rejected");
        assert_eq!(error.kind(), ErrorKind::InvalidInput);
    }
}
