use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use zip_compressor::{ConfigurableDirectoryZipCompressor, ZipOptions};

fn zip_entries(zip_path: &Path) -> Vec<String> {
    let file = fs::File::open(zip_path).expect("open zip");
    let mut archive = zip::ZipArchive::new(file).expect("read zip archive");
    let mut names: Vec<String> = (0..archive.len())
        .map(|index| archive.by_index(index).expect("entry").name().to_string())
        .collect();
    names.sort();
    names
}

fn make_mixed_tree(root: &Path) -> PathBuf {
    let target = root.join("target");
    fs::create_dir_all(target.join("sub")).expect("create tree");
    fs::write(target.join("app.log"), b"log root").expect("write app.log");
    fs::write(target.join("data.txt"), b"data").expect("write data.txt");
    fs::write(target.join("sub").join("error.log"), b"log sub").expect("write error.log");
    fs::write(target.join("sub").join("result.txt"), b"result").expect("write result.txt");
    target
}

#[test]
fn test_compress_should_use_default_level() {
    let root = tempfile::tempdir().expect("tempdir");
    let target = make_mixed_tree(root.path());
    let zip_path = root.path().join("out.zip");

    ConfigurableDirectoryZipCompressor::new(target, zip_path.clone())
        .compress()
        .expect("compress should succeed");

    assert!(zip_path.is_file());
}

#[test]
fn test_compress_should_accept_level_0() {
    let root = tempfile::tempdir().expect("tempdir");
    let target = make_mixed_tree(root.path());
    let zip_path = root.path().join("out.zip");

    ConfigurableDirectoryZipCompressor::new(target, zip_path.clone())
        .with_compression_level(0)
        .expect("level 0 is valid")
        .compress()
        .expect("compress should succeed");

    assert!(zip_path.is_file());
}

#[test]
fn test_compress_should_accept_level_9() {
    let root = tempfile::tempdir().expect("tempdir");
    let target = make_mixed_tree(root.path());
    let zip_path = root.path().join("out.zip");

    ConfigurableDirectoryZipCompressor::new(target, zip_path.clone())
        .with_compression_level(9)
        .expect("level 9 is valid")
        .compress()
        .expect("compress should succeed");

    assert!(zip_path.is_file());
}

#[test]
fn test_with_compression_level_should_reject_level_10_and_create_no_zip() {
    let root = tempfile::tempdir().expect("tempdir");
    let target = make_mixed_tree(root.path());
    let zip_path = root.path().join("out.zip");

    let error = ConfigurableDirectoryZipCompressor::new(target, zip_path.clone())
        .with_compression_level(10)
        .expect_err("level 10 must be rejected");
    assert_eq!(error.kind(), ErrorKind::InvalidInput);
    assert!(!zip_path.exists());
    assert!(!fs::File::open(zip_path.with_extension("zip.temp")).is_ok());
}

#[test]
fn test_compress_should_exclude_files_by_pattern() {
    let root = tempfile::tempdir().expect("tempdir");
    let target = make_mixed_tree(root.path());
    let zip_path = root.path().join("out.zip");

    ConfigurableDirectoryZipCompressor::new(target, zip_path.clone())
        .with_exclude_file_pattern(r"\.log$")
        .expect("pattern should compile")
        .compress()
        .expect("compress should succeed");

    let entries = zip_entries(&zip_path);
    assert!(entries.contains(&"target/data.txt".to_string()));
    assert!(entries.contains(&"target/sub/result.txt".to_string()));
    assert!(!entries.iter().any(|name| name.ends_with(".log")));
}

#[test]
fn test_compress_should_exclude_directories_by_pattern() {
    let root = tempfile::tempdir().expect("tempdir");
    let target = root.path().join("target");
    for directory in ["data", "cache", "backup"] {
        fs::create_dir_all(target.join(directory)).expect("create dir");
        fs::write(target.join(directory).join("file.txt"), b"content")
            .expect("write file");
    }
    let zip_path = root.path().join("out.zip");

    ConfigurableDirectoryZipCompressor::new(target, zip_path.clone())
        .with_exclude_directory_pattern(r"^cache$")
        .expect("pattern should compile")
        .compress()
        .expect("compress should succeed");

    let entries = zip_entries(&zip_path);
    assert!(entries.contains(&"target/data/file.txt".to_string()));
    assert!(entries.contains(&"target/backup/file.txt".to_string()));
    assert!(!entries.iter().any(|name| name.contains("cache")));
}

#[test]
fn test_compress_should_exclude_on_any_matching_pattern() {
    let root = tempfile::tempdir().expect("tempdir");
    let target = root.path().join("target");
    fs::create_dir(&target).expect("create target");
    fs::write(target.join("a.log"), b"1").expect("write a.log");
    fs::write(target.join("b.tmp"), b"2").expect("write b.tmp");
    fs::write(target.join("c.txt"), b"3").expect("write c.txt");
    let zip_path = root.path().join("out.zip");

    ConfigurableDirectoryZipCompressor::new(target, zip_path.clone())
        .with_exclude_file_pattern(r"\.log$")
        .expect("pattern should compile")
        .with_exclude_file_pattern(r"\.tmp$")
        .expect("pattern should compile")
        .compress()
        .expect("compress should succeed");

    let entries = zip_entries(&zip_path);
    assert!(entries.contains(&"target/c.txt".to_string()));
    assert!(!entries.iter().any(|name| name.ends_with("a.log")));
    assert!(!entries.iter().any(|name| name.ends_with("b.tmp")));
}

#[test]
fn test_compress_should_exclude_multiple_directories() {
    let root = tempfile::tempdir().expect("tempdir");
    let target = root.path().join("target");
    for directory in ["cache", "temp", "keep"] {
        fs::create_dir_all(target.join(directory)).expect("create dir");
        fs::write(target.join(directory).join("f.txt"), b"x").expect("write file");
    }
    let zip_path = root.path().join("out.zip");

    ConfigurableDirectoryZipCompressor::new(target, zip_path.clone())
        .with_exclude_directory_pattern(r"^cache$")
        .expect("pattern should compile")
        .with_exclude_directory_pattern(r"^temp$")
        .expect("pattern should compile")
        .compress()
        .expect("compress should succeed");

    let entries = zip_entries(&zip_path);
    assert!(entries.contains(&"target/keep/f.txt".to_string()));
    assert!(!entries.iter().any(|name| name.contains("cache")));
    assert!(!entries.iter().any(|name| name.contains("target/temp")));
}

#[test]
fn test_exclude_file_pattern_should_match_base_name_only() {
    let root = tempfile::tempdir().expect("tempdir");
    let target = root.path().join("target");
    fs::create_dir_all(target.join("sub")).expect("create tree");
    fs::write(target.join("app"), b"exact").expect("write app");
    fs::write(target.join("app.log"), b"not exact").expect("write app.log");
    fs::write(target.join("sub").join("app"), b"nested exact").expect("write sub app");
    let zip_path = root.path().join("out.zip");

    ConfigurableDirectoryZipCompressor::new(target, zip_path.clone())
        .with_exclude_file_pattern(r"^app$")
        .expect("pattern should compile")
        .compress()
        .expect("compress should succeed");

    let entries = zip_entries(&zip_path);
    assert!(entries.contains(&"target/app.log".to_string()));
    assert!(!entries.iter().any(|name| name.ends_with("target/app")));
    assert!(!entries.iter().any(|name| name.ends_with("sub/app")));
}

#[test]
fn test_exclude_directory_pattern_should_match_base_name_only() {
    let root = tempfile::tempdir().expect("tempdir");
    let target = root.path().join("target");
    fs::create_dir_all(target.join("nested")).expect("create nested");
    fs::create_dir_all(target.join("mynested")).expect("create mynested");
    fs::write(target.join("nested").join("f.txt"), b"excluded").expect("write nested");
    fs::write(target.join("mynested").join("f.txt"), b"kept").expect("write mynested");
    let zip_path = root.path().join("out.zip");

    ConfigurableDirectoryZipCompressor::new(target, zip_path.clone())
        .with_exclude_directory_pattern(r"^nested$")
        .expect("pattern should compile")
        .compress()
        .expect("compress should succeed");

    let entries = zip_entries(&zip_path);
    assert!(entries.contains(&"target/mynested/f.txt".to_string()));
    assert!(!entries.iter().any(|name| name.contains("target/nested")));
}

#[test]
fn test_with_exclude_file_pattern_should_reject_invalid_regex_and_create_no_zip() {
    let root = tempfile::tempdir().expect("tempdir");
    let target = make_mixed_tree(root.path());
    let zip_path = root.path().join("out.zip");

    let error = ConfigurableDirectoryZipCompressor::new(target, zip_path.clone())
        .with_exclude_file_pattern(r"\.log$[")
        .expect_err("invalid regex must be rejected");
    assert_eq!(error.kind(), ErrorKind::InvalidInput);
    assert!(!zip_path.exists());
}

#[test]
fn test_new_with_should_apply_options() {
    let root = tempfile::tempdir().expect("tempdir");
    let target = make_mixed_tree(root.path());
    let zip_path = root.path().join("out.zip");

    let options = ZipOptions::new()
        .with_compression_level(9)
        .expect("level is valid")
        .with_exclude_file_pattern(r"\.log$")
        .expect("pattern should compile");

    ConfigurableDirectoryZipCompressor::new_with(target, zip_path.clone(), options)
        .compress()
        .expect("compress should succeed");

    let entries = zip_entries(&zip_path);
    assert!(entries.contains(&"target/data.txt".to_string()));
    assert!(!entries.iter().any(|name| name.ends_with(".log")));
}
