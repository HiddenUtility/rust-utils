use std::fs;
use std::io::ErrorKind;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use file_directory_copier::FileCopier;

fn make_source(root: &Path, contents: &str) -> PathBuf {
    let source = root.join("source");
    fs::create_dir(&source).expect("create source dir");
    let file = source.join("data.txt");
    fs::write(&file, contents).expect("write source file");
    file
}

#[tokio::test]
async fn test_copy_regular_file_contents_match() {
    let root = tempfile::tempdir().expect("tempdir");
    let source = make_source(root.path(), "hello world");
    let dest_dir = root.path().join("destination");

    FileCopier::new(source, dest_dir.clone())
        .copy_async()
        .await
        .expect("copy should succeed");

    assert_eq!(
        fs::read_to_string(dest_dir.join("data.txt")).expect("read destination"),
        "hello world"
    );
}

#[tokio::test]
async fn test_copy_creates_missing_destination_dir() {
    let root = tempfile::tempdir().expect("tempdir");
    let source = make_source(root.path(), "nested");
    let dest_dir = root.path().join("a").join("b").join("c");

    FileCopier::new(source, dest_dir.clone())
        .copy_async()
        .await
        .expect("copy should succeed");

    assert_eq!(
        fs::read_to_string(dest_dir.join("data.txt")).expect("read destination"),
        "nested"
    );
}

#[tokio::test]
async fn test_copy_replaces_existing_same_name_file() {
    let root = tempfile::tempdir().expect("tempdir");
    let source = make_source(root.path(), "new content");
    let dest_dir = root.path().join("destination");
    fs::create_dir(&dest_dir).expect("create dest dir");
    fs::write(dest_dir.join("data.txt"), "old content").expect("write old dest");

    FileCopier::new(source, dest_dir.clone())
        .copy_async()
        .await
        .expect("copy should succeed");

    assert_eq!(
        fs::read_to_string(dest_dir.join("data.txt")).expect("read destination"),
        "new content"
    );
}

#[tokio::test]
async fn test_copy_missing_source_returns_error() {
    let root = tempfile::tempdir().expect("tempdir");
    let missing = root.path().join("nope.txt");

    let result = FileCopier::new(missing, root.path().join("out"))
        .copy_async()
        .await;

    let err = result.expect_err("copy of missing source must fail");
    assert_eq!(err.kind(), ErrorKind::NotFound);
}

#[tokio::test]
async fn test_copy_removes_preexisting_temp_file() {
    let root = tempfile::tempdir().expect("tempdir");
    let source = make_source(root.path(), "fresh");
    let dest_dir = root.path().join("destination");
    fs::create_dir(&dest_dir).expect("create dest dir");
    fs::write(dest_dir.join("data.txt.temp"), "stale temp").expect("write stale temp");

    FileCopier::new(source, dest_dir.clone())
        .copy_async()
        .await
        .expect("copy should succeed");

    assert!(
        !dest_dir.join("data.txt.temp").exists(),
        "temp must be gone"
    );
    assert_eq!(
        fs::read_to_string(dest_dir.join("data.txt")).expect("read destination"),
        "fresh"
    );
}

#[tokio::test]
async fn test_copy_failure_when_temp_is_directory_preserves_source() {
    let root = tempfile::tempdir().expect("tempdir");
    let source = make_source(root.path(), "payload");
    let dest_dir = root.path().join("destination");
    fs::create_dir(&dest_dir).expect("create dest dir");
    fs::create_dir(dest_dir.join("data.txt.temp")).expect("create wrong-type temp");

    let result = FileCopier::new(source.clone(), dest_dir).copy_async().await;

    assert!(result.is_err(), "copy must fail on wrong-type temp");
    assert!(source.exists(), "source must be preserved");
}

#[tokio::test]
async fn test_copy_preserves_source_file() {
    let root = tempfile::tempdir().expect("tempdir");
    let source = make_source(root.path(), "keep me");

    FileCopier::new(source.clone(), root.path().join("destination"))
        .copy_async()
        .await
        .expect("copy should succeed");

    assert!(source.exists());
    assert_eq!(fs::read_to_string(&source).expect("read source"), "keep me");
}

#[tokio::test]
async fn test_move_removes_source_after_copy() {
    let root = tempfile::tempdir().expect("tempdir");
    let source = make_source(root.path(), "moving");
    let dest_dir = root.path().join("destination");

    FileCopier::new(source.clone(), dest_dir.clone())
        .move_file_async()
        .await
        .expect("move should succeed");

    assert!(!source.exists(), "source must be removed");
    assert_eq!(
        fs::read_to_string(dest_dir.join("data.txt")).expect("read destination"),
        "moving"
    );
}

#[tokio::test]
async fn test_move_destination_creation_failure_preserves_source() {
    let root = tempfile::tempdir().expect("tempdir");
    let source = make_source(root.path(), "stay");
    fs::write(root.path().join("blocked"), "blocker").expect("write blocker");
    let dest_dir = root.path().join("blocked").join("out");

    let result = FileCopier::new(source.clone(), dest_dir)
        .move_file_async()
        .await;

    assert!(result.is_err(), "move must fail");
    assert!(source.exists(), "source must be preserved");
}

#[tokio::test]
async fn test_copy_same_path_rejected() {
    let root = tempfile::tempdir().expect("tempdir");
    let source = make_source(root.path(), "self");

    let result = FileCopier::new(source, root.path().join("source"))
        .copy_async()
        .await;

    let err = result.expect_err("copy onto itself must fail");
    assert_eq!(err.kind(), ErrorKind::InvalidInput);
}

#[tokio::test]
async fn test_copy_symlink_copies_link_itself() {
    let root = tempfile::tempdir().expect("tempdir");
    let source_dir = root.path().join("source");
    fs::create_dir(&source_dir).expect("create source dir");
    fs::write(source_dir.join("target.txt"), "target data").expect("write target");
    let link = source_dir.join("link.txt");
    std::os::unix::fs::symlink(Path::new("target.txt"), &link).expect("symlink");

    let dest_dir = root.path().join("destination");
    FileCopier::new(link.clone(), dest_dir.clone())
        .copy_async()
        .await
        .expect("copy should succeed");

    let dest_link = dest_dir.join("link.txt");
    let metadata = fs::symlink_metadata(&dest_link).expect("dest link metadata");
    assert!(
        metadata.file_type().is_symlink(),
        "destination must be a symlink"
    );
    assert_eq!(
        fs::read_link(&dest_link).expect("read_link"),
        PathBuf::from("target.txt")
    );
}

#[tokio::test]
async fn test_move_source_removal_failure_keeps_destination() {
    if is_root_user() {
        eprintln!("skipped: permission tests are ineffective as root");
        return;
    }
    let root = tempfile::tempdir().expect("tempdir");
    let source_dir = root.path().join("src");
    fs::create_dir(&source_dir).expect("create src dir");
    let source = source_dir.join("data.txt");
    fs::write(&source, "payload").expect("write source");
    let dest_dir = root.path().join("destination");

    fs::set_permissions(&source_dir, fs::Permissions::from_mode(0o500)).expect("lock source dir");
    let result = FileCopier::new(source, dest_dir.clone())
        .move_file_async()
        .await;
    fs::set_permissions(&source_dir, fs::Permissions::from_mode(0o700)).expect("unlock source dir");

    let err = result.expect_err("source removal must fail");
    assert_eq!(err.kind(), ErrorKind::PermissionDenied);
    assert_eq!(
        fs::read_to_string(dest_dir.join("data.txt")).expect("read destination"),
        "payload"
    );
}

fn is_root_user() -> bool {
    std::process::Command::new("id")
        .arg("-u")
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).trim() == "0")
        .unwrap_or(false)
}
