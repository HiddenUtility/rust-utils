use std::fs;
use std::io::ErrorKind;
#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::path::Path;

use file_directory_copier::FilteredDirectoryCopier;

fn build_project(root: &Path) {
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(root.join("target").join("debug")).unwrap();
    fs::create_dir_all(root.join("logs")).unwrap();
    fs::create_dir_all(root.join(".git")).unwrap();
    fs::write(root.join("src").join("main.rs"), "fn main() {}").unwrap();
    fs::write(root.join("target").join("debug").join("build.log"), "dbg").unwrap();
    fs::write(root.join("logs").join("app.log"), "app").unwrap();
    fs::write(root.join("logs").join("error.log"), "err").unwrap();
    fs::write(root.join(".git").join("config"), "[core]").unwrap();
}

#[tokio::test]
async fn test_exclude_file_should_exclude_matching_files() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("project");
    build_project(&source);
    let dest = tmp.path().join("backup").join("project");

    FilteredDirectoryCopier::new(source, dest.clone())
        .exclude_file(r"\.log$")
        .unwrap()
        .copy_async()
        .await
        .unwrap();

    assert!(!dest.join("logs").join("app.log").exists());
    assert!(!dest.join("logs").join("error.log").exists());
    assert!(!dest.join("target").join("debug").join("build.log").exists());
}

#[tokio::test]
async fn test_exclude_dir_should_exclude_matching_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("project");
    build_project(&source);
    let dest = tmp.path().join("backup").join("project");

    FilteredDirectoryCopier::new(source, dest.clone())
        .exclude_dir(r"^target$")
        .unwrap()
        .copy_async()
        .await
        .unwrap();

    assert!(!dest.join("target").exists());
}

#[tokio::test]
async fn test_exclude_dir_should_exclude_entire_subtree() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("project");
    build_project(&source);
    let dest = tmp.path().join("backup").join("project");

    FilteredDirectoryCopier::new(source, dest.clone())
        .exclude_dir(r"^\.git$")
        .unwrap()
        .copy_async()
        .await
        .unwrap();

    assert!(!dest.join(".git").exists());
    assert!(!dest.join(".git").join("config").exists());
}

#[tokio::test]
async fn test_exclude_should_apply_multiple_patterns() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("project");
    build_project(&source);
    let dest = tmp.path().join("backup").join("project");

    FilteredDirectoryCopier::new(source, dest.clone())
        .exclude_file(r"\.log$")
        .unwrap()
        .exclude_dir(r"^target$")
        .unwrap()
        .exclude_dir(r"^\.git$")
        .unwrap()
        .copy_async()
        .await
        .unwrap();

    assert!(dest.join("src").join("main.rs").is_file());
    assert!(dest.join("logs").is_dir());
    assert!(!dest.join("logs").join("app.log").exists());
    assert!(!dest.join("target").exists());
    assert!(!dest.join(".git").exists());
}

#[tokio::test]
async fn test_exclude_file_should_fail_on_invalid_regex() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("project");
    build_project(&source);
    let dest = tmp.path().join("backup").join("project");

    let result = FilteredDirectoryCopier::new(source, dest).exclude_file(r"[");

    let err = result.expect_err("an invalid exclusion regex must fail at configuration time");
    assert_eq!(err.kind(), ErrorKind::InvalidInput);
}

#[tokio::test]
async fn test_exclude_should_support_method_chaining() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("project");
    build_project(&source);
    let dest = tmp.path().join("backup").join("project");

    let copier = FilteredDirectoryCopier::new(source, dest.clone())
        .exclude_file(r"\.log$")
        .unwrap()
        .exclude_dir(r"^target$")
        .unwrap()
        .exclude_dir(r"^\.git$")
        .unwrap();
    copier.copy_async().await.unwrap();

    assert!(dest.join("src").join("main.rs").is_file());
    assert!(!dest.join("logs").join("app.log").exists());
    assert!(!dest.join("target").exists());
    assert!(!dest.join(".git").exists());
}

#[tokio::test]
async fn test_copy_should_copy_empty_directories_when_not_excluded() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("project");
    fs::create_dir_all(source.join("empty")).unwrap();
    fs::write(source.join("root.txt"), "root").unwrap();
    let dest = tmp.path().join("backup").join("project");

    FilteredDirectoryCopier::new(source, dest.clone())
        .copy_async()
        .await
        .unwrap();

    assert!(dest.join("empty").is_dir());
    assert!(dest.join("root.txt").is_file());
}

#[tokio::test]
async fn test_exclude_should_match_file_and_directory_names_independently() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("project");
    fs::create_dir_all(&source).unwrap();
    // A file and a directory with distinct names that only one pattern matches.
    fs::write(source.join("notes"), "a file named notes").unwrap();
    fs::create_dir_all(source.join("notes_dir")).unwrap();
    fs::write(source.join("notes_dir").join("inner.txt"), "inner").unwrap();
    let dest = tmp.path().join("backup").join("project");

    // Exclude only the directory named "notes_dir"; the file "notes" must remain.
    FilteredDirectoryCopier::new(source, dest.clone())
        .exclude_dir(r"^notes_dir$")
        .unwrap()
        .copy_async()
        .await
        .unwrap();

    assert!(dest.join("notes").is_file());
    assert!(!dest.join("notes_dir").exists());
}

#[tokio::test]
async fn test_exclude_file_should_keep_parent_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("project");
    fs::create_dir_all(source.join("logs")).unwrap();
    fs::write(source.join("logs").join("app.log"), "app").unwrap();
    fs::write(source.join("logs").join("keep.txt"), "keep").unwrap();
    let dest = tmp.path().join("backup").join("project");

    FilteredDirectoryCopier::new(source, dest.clone())
        .exclude_file(r"\.log$")
        .unwrap()
        .copy_async()
        .await
        .unwrap();

    assert!(dest.join("logs").is_dir());
    assert!(dest.join("logs").join("keep.txt").is_file());
    assert!(!dest.join("logs").join("app.log").exists());
}

#[cfg(unix)]
#[tokio::test]
async fn test_copy_should_apply_file_patterns_to_symlinks() {
    let tmp = tempfile::tempdir().unwrap();
    let outside = tmp.path().join("outside.txt");
    fs::write(&outside, "outside").unwrap();

    let source = tmp.path().join("project");
    fs::create_dir_all(&source).unwrap();
    let link = source.join("data.log");
    symlink(&outside, &link).unwrap();
    fs::write(source.join("real.txt"), "real").unwrap();
    let dest = tmp.path().join("backup").join("project");

    FilteredDirectoryCopier::new(source, dest.clone())
        .exclude_file(r"\.log$")
        .unwrap()
        .copy_async()
        .await
        .unwrap();

    // The symlink (treated as a file entry) is excluded by name; real.txt stays.
    assert!(!dest.join("data.log").exists());
    assert!(dest.join("real.txt").is_file());
}

#[tokio::test]
async fn test_move_should_remove_source_after_filtered_copy() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("project");
    build_project(&source);
    let dest = tmp.path().join("backup").join("project");

    FilteredDirectoryCopier::new(source.clone(), dest.clone())
        .exclude_dir(r"^target$")
        .unwrap()
        .move_dir_async()
        .await
        .unwrap();

    assert!(!source.exists());
    assert!(dest.join("src").join("main.rs").is_file());
    assert!(!dest.join("target").exists());
}
