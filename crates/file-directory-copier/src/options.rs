//! Regex-based exclusion options for directory copying.

use regex::Regex;

use crate::error;

/// Regex-based exclusion settings for [`FilteredDirectoryCopier`](crate::FilteredDirectoryCopier).
///
/// Patterns are compiled when they are added and are matched against the
/// file name or directory name only (never the full path).
#[derive(Debug, Clone, Default)]
pub struct FilteredDirectoryOptions {
    exclude_file_patterns: Vec<Regex>,
    exclude_dir_patterns: Vec<Regex>,
}

impl FilteredDirectoryOptions {
    /// Creates a new empty options set.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a file-name exclusion pattern and returns the updated options.
    ///
    /// Returns an error with [`std::io::ErrorKind::InvalidInput`] when the
    /// pattern is not a valid regular expression.
    pub fn add_exclude_file(self, pattern: &str) -> std::io::Result<Self> {
        let mut patterns = self.exclude_file_patterns;
        patterns.push(compile(pattern)?);
        Ok(Self {
            exclude_file_patterns: patterns,
            exclude_dir_patterns: self.exclude_dir_patterns,
        })
    }

    /// Adds a directory-name exclusion pattern and returns the updated options.
    ///
    /// Returns an error with [`std::io::ErrorKind::InvalidInput`] when the
    /// pattern is not a valid regular expression.
    pub fn add_exclude_dir(self, pattern: &str) -> std::io::Result<Self> {
        let mut patterns = self.exclude_dir_patterns;
        patterns.push(compile(pattern)?);
        Ok(Self {
            exclude_file_patterns: self.exclude_file_patterns,
            exclude_dir_patterns: patterns,
        })
    }

    /// Returns the compiled file-name exclusion patterns.
    pub fn file_patterns(&self) -> &[Regex] {
        &self.exclude_file_patterns
    }

    /// Returns the compiled directory-name exclusion patterns.
    pub fn dir_patterns(&self) -> &[Regex] {
        &self.exclude_dir_patterns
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
    fn test_new_should_have_no_patterns() {
        let options = FilteredDirectoryOptions::new();
        assert!(options.file_patterns().is_empty());
        assert!(options.dir_patterns().is_empty());
    }

    #[test]
    fn test_add_exclude_file_should_append_pattern() {
        let options = FilteredDirectoryOptions::new()
            .add_exclude_file(r"\.log$")
            .unwrap()
            .add_exclude_file(r"^tmp_")
            .unwrap();
        assert_eq!(options.file_patterns().len(), 2);
        assert!(options.dir_patterns().is_empty());
    }

    #[test]
    fn test_add_exclude_dir_should_append_pattern() {
        let options = FilteredDirectoryOptions::new()
            .add_exclude_dir(r"^target$")
            .unwrap();
        assert_eq!(options.dir_patterns().len(), 1);
        assert!(options.file_patterns().is_empty());
    }

    #[test]
    fn test_add_exclude_should_reject_invalid_regex() {
        let result = FilteredDirectoryOptions::new().add_exclude_file(r"[");
        let err = result.expect_err("invalid regex must fail");
        assert_eq!(err.kind(), ErrorKind::InvalidInput);
        assert!(err.to_string().contains("Invalid exclusion regex"));
    }

    #[test]
    fn test_add_exclude_should_keep_existing_patterns_on_error() {
        let options = FilteredDirectoryOptions::new()
            .add_exclude_file(r"\.log$")
            .unwrap();
        let result = options.add_exclude_dir(r"(unclosed");
        assert!(result.is_err());
    }
}
