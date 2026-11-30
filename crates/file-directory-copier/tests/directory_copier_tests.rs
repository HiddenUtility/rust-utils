use std::fs;
use std::io::ErrorKind;
#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::path::Path;

use file_directory_copier::DirectoryCopier;

fn build_tree(root: &Path) {
    fs::create_dir_all(root.join("sub").join("deep")).unwrap();
    fs::write(root.join("a.txt"), "content-a").unwrap();
    fs::write(root.join("sub").join("b.txt"), "content-b").unwrap();
    fs::write(root.join("sub").join("deep").join("c.txt"), "content-c").unwrap();
}

fn assert_copied_tree(dest: &Path) {
    assert!(dest.is_dir());
    assert_eq!(fs::read_to_string(dest.join("a.txt")).unwrap(), "content-a");
    assert_eq!(
        fs::read_to_string(dest.join("sub").join("b.txt")).unwrap(),
        "content-b"
    );
    assert_eq!(
        fs::read_to_string(dest.join("sub").join("deep").join("c.txt")).unwrap(),
        "content-c"
    );
}

#[tokio::test]
async fn test_copy_should_copy_regular_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    build_tree(&source);
    let dest = tmp.path().join("destination").join("backup");

    DirectoryCopier::new(source, dest.clone())
        .copy_async()
        .await
        .unwrap();

    assert_copied_tree(&dest);
}

#[tokio::test]
async fn test_copy_should_preserve_nested_structure() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    fs::create_dir_all(source.join("l1").join("l2").join("l3")).unwrap();
    fs::write(
        source.join("l1").join("l2").join("l3").join("leaf.txt"),
        "leaf",
    )
    .unwrap();
    let dest = tmp.path().join("dest");

    DirectoryCopier::new(source, dest.clone())
        .copy_async()
        .await
        .unwrap();

    assert!(dest.join("l1").join("l2").join("l3").is_dir());
    assert_eq!(
        fs::read_to_string(dest.join("l1").join("l2").join("l3").join("leaf.txt")).unwrap(),
        "leaf"
    );
}

#[tokio::test]
async fn test_copy_should_copy_empty_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("empty_source");
    fs::create_dir_all(&source).unwrap();
    let dest = tmp.path().join("empty_dest");

    DirectoryCopier::new(source, dest.clone())
        .copy_async()
        .await
        .unwrap();

    assert!(dest.is_dir());
    assert_eq!(fs::read_dir(&dest).unwrap().count(), 0);
}

#[tokio::test]
async fn test_copy_should_replace_existing_destination_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    build_tree(&source);
    let dest = tmp.path().join("dest");
    fs::create_dir_all(&dest).unwrap();
    fs::write(dest.join("stale.txt"), "stale").unwrap();

    DirectoryCopier::new(source, dest.clone())
        .copy_async()
        .await
        .unwrap();

    assert!(!dest.join("stale.txt").exists());
    assert_copied_tree(&dest);
}

#[tokio::test]
async fn test_copy_should_remove_preexisting_temp_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    build_tree(&source);
    let dest = tmp.path().join("dest");
    let stale_temp = tmp.path().join("dest_temp");
    fs::create_dir_all(&stale_temp).unwrap();
    fs::write(stale_temp.join("junk.txt"), "junk").unwrap();

    DirectoryCopier::new(source, dest.clone())
        .copy_async()
        .await
        .unwrap();

    assert!(!stale_temp.exists());
    assert_copied_tree(&dest);
}

#[tokio::test]
async fn test_copy_should_fail_when_source_is_missing() {
    let tmp = tempfile::tempdir().unwrap();

    let result = DirectoryCopier::new(tmp.path().join("nope"), tmp.path().join("dest"))
        .copy_async()
        .await;

    let err = result.expect_err("copy of a missing source directory must fail");
    assert_eq!(err.kind(), ErrorKind::NotFound);
}

#[tokio::test]
async fn test_copy_should_keep_source_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    build_tree(&source);

    DirectoryCopier::new(source.clone(), tmp.path().join("dest"))
        .copy_async()
        .await
        .unwrap();

    assert!(source.is_dir());
    assert!(source.join("a.txt").is_file());
}

#[tokio::test]
async fn test_move_should_remove_source_after_copy() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    build_tree(&source);
    let dest = tmp.path().join("dest");

    DirectoryCopier::new(source.clone(), dest.clone())
        .move_dir_async()
        .await
        .unwrap();

    assert!(!source.exists());
    assert_copied_tree(&dest);
}

#[tokio::test]
async fn test_move_should_keep_source_when_destination_is_unavailable() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    build_tree(&source);
    let blocker = tmp.path().join("blocker");
    fs::write(&blocker, "i am a file, not a directory").unwrap();

    let result = DirectoryCopier::new(source.clone(), blocker.join("sub"))
        .move_dir_async()
        .await;

    assert!(
        result.is_err(),
        "destination under a regular file must fail"
    );
    assert!(source.is_dir());
}

#[tokio::test]
async fn test_copy_should_fail_when_destination_is_inside_source() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    build_tree(&source);

    let result = DirectoryCopier::new(source.clone(), source.join("inner"))
        .copy_async()
        .await;

    let err = result.expect_err("destination inside the source directory must fail");
    assert_eq!(err.kind(), ErrorKind::InvalidInput);
    assert!(source.join("a.txt").is_file());
}

#[tokio::test]
async fn test_copy_should_fail_when_source_and_destination_are_the_same() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    build_tree(&source);

    let result = DirectoryCopier::new(source.clone(), tmp.path().join("source"))
        .copy_async()
        .await;

    let err = result.expect_err("copying a directory onto itself must fail");
    assert_eq!(err.kind(), ErrorKind::InvalidInput);
}

#[cfg(unix)]
#[tokio::test]
async fn test_copy_should_copy_symlinks_itself() {
    let tmp = tempfile::tempdir().unwrap();
    let outside_file = tmp.path().join("outside").join("target.txt");
    fs::create_dir_all(outside_file.parent().unwrap()).unwrap();
    fs::write(&outside_file, "outside content").unwrap();
    let outside_dir = tmp.path().join("outside_dir");
    fs::create_dir_all(&outside_dir).unwrap();

    let source = tmp.path().join("source");
    build_tree(&source);
    symlink(&outside_file, source.join("file_link")).unwrap();
    symlink(&outside_dir, source.join("dir_link")).unwrap();

    let dest = tmp.path().join("dest");
    DirectoryCopier::new(source, dest.clone())
        .copy_async()
        .await
        .unwrap();

    let file_link = dest.join("file_link");
    assert!(
        fs::symlink_metadata(&file_link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_link(&file_link).unwrap(), outside_file);
    let dir_link = dest.join("dir_link");
    assert!(
        fs::symlink_metadata(&dir_link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_link(&dir_link).unwrap(), outside_dir);
}

#[cfg(unix)]
#[tokio::test]
async fn test_copy_should_not_follow_cyclic_symlink() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    fs::create_dir_all(source.join("sub")).unwrap();
    fs::write(source.join("sub").join("b.txt"), "content-b").unwrap();
    symlink(&source, source.join("sub").join("loop_link")).unwrap();

    let dest = tmp.path().join("dest");
    DirectoryCopier::new(source.clone(), dest.clone())
        .copy_async()
        .await
        .unwrap();

    let loop_link = dest.join("sub").join("loop_link");
    assert!(
        fs::symlink_metadata(&loop_link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_link(&loop_link).unwrap(), source);
}

#[cfg(unix)]
fn create_fifo(path: &Path) -> bool {
    std::process::Command::new("mkfifo")
        .arg(path)
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

#[cfg(unix)]
#[tokio::test]
async fn test_copy_should_fail_on_special_file_and_clean_temp() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    fs::create_dir_all(&source).unwrap();
    fs::write(source.join("a.txt"), "content-a").unwrap();
    let fifo = source.join("pipe");
    if !create_fifo(&fifo) {
        eprintln!("skipping: mkfifo is not available on this system");
        return;
    }
    let dest = tmp.path().join("dest");
    fs::create_dir_all(&dest).unwrap();
    fs::write(dest.join("stale.txt"), "stale").unwrap();

    let result = DirectoryCopier::new(source, dest.clone())
        .copy_async()
        .await;

    let err = result.expect_err("copying a directory containing a FIFO must fail");
    assert_eq!(err.kind(), ErrorKind::Unsupported);
    assert_eq!(fs::read_to_string(dest.join("stale.txt")).unwrap(), "stale");
    assert!(!tmp.path().join("dest_temp").exists());
}
