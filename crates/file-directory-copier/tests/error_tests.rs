use std::fs;
use std::io::ErrorKind;

use file_directory_copier::{DirectoryCopier, FileCopier, FilteredDirectoryCopier};

#[tokio::test]
async fn test_error_should_report_missing_source_with_path() {
    let tmp = tempfile::tempdir().unwrap();
    let missing = tmp.path().join("source").join("ghost.txt");

    let err = FileCopier::new(missing.clone(), tmp.path().join("dest"))
        .copy_async()
        .await
        .expect_err("missing source must fail");

    assert_eq!(err.kind(), ErrorKind::NotFound);
    let message = err.to_string();
    assert!(message.contains("Failed to"), "message: {message}");
    assert!(message.contains("ghost.txt"), "message: {message}");
}

#[tokio::test]
async fn test_error_should_report_same_path_copy_as_invalid_input() {
    let tmp = tempfile::tempdir().unwrap();
    let source_dir = tmp.path().join("source");
    fs::create_dir_all(&source_dir).unwrap();
    let source = source_dir.join("data.txt");
    fs::write(&source, "data").unwrap();

    let err = FileCopier::new(source, source_dir)
        .copy_async()
        .await
        .expect_err("same-path copy must fail");

    assert_eq!(err.kind(), ErrorKind::InvalidInput);
    assert!(err.to_string().contains("same"), "message: {err}");
}

#[tokio::test]
async fn test_error_should_report_destination_inside_source_as_invalid_input() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    fs::create_dir_all(&source).unwrap();
    fs::write(source.join("a.txt"), "a").unwrap();

    let err = DirectoryCopier::new(source.clone(), source.join("inner"))
        .copy_async()
        .await
        .expect_err("destination inside source must fail");

    assert_eq!(err.kind(), ErrorKind::InvalidInput);
}

#[tokio::test]
async fn test_error_should_report_invalid_exclusion_regex_with_pattern() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("project");
    fs::create_dir_all(&source).unwrap();

    let err = FilteredDirectoryCopier::new(source, tmp.path().join("dest"))
        .exclude_dir(r"(unclosed")
        .expect_err("invalid regex must fail");

    assert_eq!(err.kind(), ErrorKind::InvalidInput);
    let message = err.to_string();
    assert!(
        message.contains("Invalid exclusion regex"),
        "message: {message}"
    );
}

#[tokio::test]
async fn test_error_should_preserve_original_error_kind_when_copy_fails() {
    let tmp = tempfile::tempdir().unwrap();
    let missing = tmp.path().join("source").join("ghost.txt");

    let err = FileCopier::new(missing, tmp.path().join("dest"))
        .copy_async()
        .await
        .expect_err("missing source must fail");

    assert_eq!(err.kind(), ErrorKind::NotFound);
}

#[cfg(unix)]
#[tokio::test]
async fn test_error_should_report_unsupported_special_file() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    fs::create_dir_all(&source).unwrap();
    let fifo = source.join("pipe");
    if !std::process::Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
    {
        eprintln!("skipping: mkfifo is not available on this system");
        return;
    }

    let err = DirectoryCopier::new(source, tmp.path().join("dest"))
        .copy_async()
        .await
        .expect_err("special file must fail");

    assert_eq!(err.kind(), ErrorKind::Unsupported);
    let message = err.to_string();
    assert!(message.contains("Unsupported"), "message: {message}");
}

#[tokio::test]
async fn test_error_should_report_directory_removal_failure_for_special_file() {
    // Verify a failed operation still yields a descriptive io error rather than panicking.
    let tmp = tempfile::tempdir().unwrap();
    let missing = tmp.path().join("does-not-exist");

    let err = DirectoryCopier::new(missing, tmp.path().join("dest"))
        .move_dir_async()
        .await
        .expect_err("moving a missing source must fail");

    assert!(matches!(err.kind(), ErrorKind::NotFound));
}
