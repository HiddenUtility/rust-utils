//! Asynchronous core implementation shared by the public copier types.
//!
//! Path bookkeeping (temporary names, backup paths, path comparison) is
//! shared here; the actual file system work is performed asynchronously
//! with `tokio::fs` by the [`file`](self::file) and
//! [`directory`](self::directory) modules.

pub(crate) mod directory;
pub(crate) mod file;

pub(crate) use directory::{copy_directory, move_directory};
pub(crate) use file::{copy_file, move_file};

use std::io;
use std::path::{Path, PathBuf};

use tokio::fs;

use crate::error;

/// Builds the temporary file path for `dest` by appending `.temp` to the file name.
pub(crate) fn temp_file_path(dest: &Path) -> PathBuf {
    with_suffix(dest, ".temp")
}

/// Builds the temporary directory path for `dest` by appending `_temp` to the directory name.
pub(crate) fn temp_dir_path(dest: &Path) -> PathBuf {
    with_suffix(dest, "_temp")
}

fn with_suffix(dest: &Path, suffix: &str) -> PathBuf {
    let name = dest
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    dest.with_file_name(format!("{name}{suffix}"))
}

/// Reports whether `path` exists, following no symbolic link at its end.
pub(crate) async fn path_exists(path: &Path) -> bool {
    fs::symlink_metadata(path).await.is_ok()
}

/// Builds a unique backup path for `dest` from the process id and a counter.
pub(crate) async fn backup_path(dest: &Path) -> io::Result<PathBuf> {
    let pid = std::process::id();
    let mut counter = 0u32;
    while counter < 1_000_000 {
        let candidate = dest.with_file_name(format!("__backup_{pid}_{counter}"));
        if !path_exists(&candidate).await {
            return Ok(candidate);
        }
        counter += 1;
    }
    Err(error::invalid_input(format!(
        "Could not allocate a unique backup path for `{}`",
        dest.display()
    )))
}

/// Removes a pre-existing temporary path, requiring it to have the expected kind.
///
/// If the path exists with an unexpected kind (a directory where a file is
/// expected, or vice versa) the call fails instead of forcing the copy to
/// continue, as required for stale temporary data.
pub(crate) async fn remove_existing_temp(path: &Path, is_dir: bool) -> io::Result<()> {
    if !path_exists(path).await {
        return Ok(());
    }
    let file_type = fs::symlink_metadata(path)
        .await
        .map_err(|error| error::wrap(error, "read temporary path metadata", path))?
        .file_type();
    let kind_matches = if is_dir {
        file_type.is_dir()
    } else {
        !file_type.is_dir()
    };
    if !kind_matches {
        let expected_kind = if is_dir { "directory" } else { "file" };
        return Err(error::invalid_input(format!(
            "Temporary path `{}` exists but is not a {expected_kind}",
            path.display()
        )));
    }
    remove_path(path, is_dir).await
}

/// Removes `path`, dispatching on whether it is a directory.
pub(crate) async fn remove_path(path: &Path, is_dir: bool) -> io::Result<()> {
    let action = if is_dir {
        "remove temporary directory"
    } else {
        "remove temporary file"
    };
    let result = if is_dir {
        fs::remove_dir_all(path).await
    } else {
        fs::remove_file(path).await
    };
    result.map_err(|error| error::wrap(error, action, path))
}

/// Removes the temporary data and appends a note to `error` if cleanup fails.
///
/// The original copy error is always kept first; a cleanup failure must not
/// hide it. A missing temporary path (already renamed away) is not treated
/// as a cleanup failure.
pub(crate) async fn finalize_error(
    error: io::Error,
    temp_path: &Path,
    temp_is_dir: bool,
) -> io::Error {
    match remove_path(temp_path, temp_is_dir).await {
        Ok(()) => error,
        Err(cleanup_error) if cleanup_error.kind() == io::ErrorKind::NotFound => error,
        Err(cleanup_error) => io::Error::new(
            error.kind(),
            format!(
                "{error}; also failed to remove temporary path `{}`: {cleanup_error}",
                temp_path.display()
            ),
        ),
    }
}

/// Replaces `dest` with `temp_path` using the backup scheme.
///
/// The existing destination is renamed to a unique backup path first, the
/// temporary path is renamed onto the destination, and only then is the
/// backup removed. If the rename of the temporary path fails, the backup is
/// restored to the original destination.
pub(crate) async fn replace_with_backup(temp_path: &Path, dest: &Path) -> io::Result<()> {
    if !path_exists(dest).await {
        return fs::rename(temp_path, dest)
            .await
            .map_err(|error| error::wrap(error, "rename temporary path to destination", dest));
    }

    let backup = backup_path(dest).await?;
    if let Err(error) = fs::rename(dest, &backup).await {
        return Err(error::wrap(
            error,
            "rename existing destination to backup",
            dest,
        ));
    }

    if let Err(error) = fs::rename(temp_path, dest).await {
        match fs::rename(&backup, dest).await {
            Ok(()) => {}
            Err(restore_error) => {
                return Err(io::Error::new(
                    error.kind(),
                    format!(
                        "Failed to rename temporary path to destination `{}`: {error}, and failed to restore backup `{}`: {restore_error}",
                        dest.display(),
                        backup.display()
                    ),
                ));
            }
        }
        return Err(error::wrap(
            error,
            "rename temporary path to destination",
            dest,
        ));
    }

    remove_path(&backup, backup_is_directory(&backup).await)
        .await
        .map_err(|error| error::wrap(error, "remove backup", &backup))
}

async fn backup_is_directory(backup: &Path) -> bool {
    fs::symlink_metadata(backup)
        .await
        .map(|meta| meta.file_type().is_dir())
        .unwrap_or(false)
}

/// Reports whether two paths refer to the same location (lexical comparison).
pub(crate) fn same_path(a: &Path, b: &Path) -> bool {
    absolute(a) == absolute(b)
}

/// Reports whether `inner` is located at or below `outer` (component-wise).
pub(crate) fn is_within(outer: &Path, inner: &Path) -> bool {
    let outer = absolute(outer);
    let inner = absolute(inner);
    inner == outer || inner.starts_with(outer)
}

fn absolute(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|dir| dir.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    }
}

/// Creates a symbolic link at `link` pointing to `original`.
///
/// On Windows the directory variant is used when `original` is a directory,
/// otherwise the file variant.
#[cfg(unix)]
pub(crate) fn create_symlink(original: &Path, link: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(original, link)
}

#[cfg(windows)]
pub(crate) fn create_symlink(original: &Path, link: &Path) -> io::Result<()> {
    let result = if original.is_dir() {
        std::os::windows::fs::symlink_dir(original, link)
    } else {
        std::os::windows::fs::symlink_file(original, link)
    };
    result
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn test_temp_file_path_should_append_temp_suffix() {
        let dest = PathBuf::from("/a/b/file.txt");
        assert_eq!(temp_file_path(&dest), PathBuf::from("/a/b/file.txt.temp"));
    }

    #[test]
    fn test_temp_dir_path_should_append_temp_suffix() {
        let dest = PathBuf::from("/a/b/backup");
        assert_eq!(temp_dir_path(&dest), PathBuf::from("/a/b/backup_temp"));
    }

    #[tokio::test]
    async fn test_backup_path_should_be_unique_when_first_candidate_exists() {
        let tmp = tempfile::tempdir().unwrap();
        let dest = tmp.path().join("dest");
        let pid = std::process::id();
        std::fs::write(tmp.path().join(format!("__backup_{pid}_0")), "occupied").unwrap();

        let backup = backup_path(&dest).await.unwrap();
        assert_eq!(backup, tmp.path().join(format!("__backup_{pid}_1")));
    }

    #[test]
    fn test_same_path_should_match_relative_and_absolute_forms() {
        assert!(same_path(Path::new("a/b/c.txt"), Path::new("a/b/./c.txt")));
        assert!(!same_path(Path::new("a/b/c.txt"), Path::new("a/b/d.txt")));
    }

    #[test]
    fn test_is_within_should_respect_path_components() {
        assert!(is_within(Path::new("/a/b"), Path::new("/a/b/c/d")));
        assert!(is_within(Path::new("/a/b"), Path::new("/a/b")));
        assert!(!is_within(Path::new("/a/b"), Path::new("/a/bc")));
        assert!(!is_within(Path::new("/a/b"), Path::new("/a")));
    }
}
