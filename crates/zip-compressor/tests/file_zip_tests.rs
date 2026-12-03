use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use zip_compressor::FileZipCompressor;

fn write_file(dir: &Path, name: &str, contents: &str) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, contents).expect("write source file");
    path
}

fn zip_entries(zip_path: &Path) -> Vec<String> {
    let file = fs::File::open(zip_path).expect("open zip");
    let mut archive = zip::ZipArchive::new(file).expect("read zip archive");
    (0..archive.len())
        .map(|index| archive.by_index(index).expect("entry").name().to_string())
        .collect()
}

fn zip_entry_bytes(zip_path: &Path, entry_name: &str) -> Vec<u8> {
    let file = fs::File::open(zip_path).expect("open zip");
    let mut archive = zip::ZipArchive::new(file).expect("read zip archive");
    let mut entry = archive.by_name(entry_name).expect("find entry");
    let mut contents = Vec::new();
    std::io::Read::read_to_end(&mut entry, &mut contents).expect("read entry");
    contents
}

#[test]
fn test_compress_should_create_zip_with_source_contents() {
    let root = tempfile::tempdir().expect("tempdir");
    let source = write_file(root.path(), "sample.txt", "hello zip");
    let output_dir = root.path().join("output");

    FileZipCompressor::new(source.clone(), output_dir.clone())
        .compress()
        .expect("compress should succeed");

    let zip_path = output_dir.join("sample.zip");
    assert!(zip_path.is_file());
    assert_eq!(zip_entries(&zip_path), vec!["sample.txt".to_string()]);
    assert_eq!(zip_entry_bytes(&zip_path, "sample.txt"), b"hello zip");
}

#[test]
fn test_compress_should_replace_extension_with_zip() {
    let cases = [
        ("sample.txt", "sample.zip"),
        ("image.png", "image.zip"),
        ("archive.tar.gz", "archive.tar.zip"),
        ("README", "README.zip"),
    ];
    for (source_name, zip_name) in cases {
        let root = tempfile::tempdir().expect("tempdir");
        let source = write_file(root.path(), source_name, "payload");
        let output_dir = root.path().join("out");

        FileZipCompressor::new(source, output_dir.clone())
            .compress()
            .expect("compress should succeed");

        assert!(output_dir.join(zip_name).is_file(), "expected {zip_name}");
    }
}

#[test]
fn test_compress_should_create_missing_output_dir() {
    let root = tempfile::tempdir().expect("tempdir");
    let source = write_file(root.path(), "sample.txt", "nested");
    let output_dir = root.path().join("a").join("b").join("c");

    FileZipCompressor::new(source, output_dir.clone())
        .compress()
        .expect("compress should succeed");

    assert!(output_dir.join("sample.zip").is_file());
}

#[test]
fn test_compress_should_replace_existing_zip() {
    let root = tempfile::tempdir().expect("tempdir");
    let source = write_file(root.path(), "sample.txt", "new content");
    let output_dir = root.path().join("out");
    fs::create_dir(&output_dir).expect("create output dir");
    fs::write(output_dir.join("sample.zip"), b"old zip bytes").expect("write old zip");

    FileZipCompressor::new(source, output_dir.clone())
        .compress()
        .expect("compress should succeed");

    assert_eq!(zip_entry_bytes(&output_dir.join("sample.zip"), "sample.txt"), b"new content");
}

#[test]
fn test_compress_should_keep_source_file() {
    let root = tempfile::tempdir().expect("tempdir");
    let source = write_file(root.path(), "sample.txt", "keep me");

    FileZipCompressor::new(source.clone(), root.path().join("out"))
        .compress()
        .expect("compress should succeed");

    assert!(source.is_file());
}

#[test]
fn test_compress_and_remove_source_should_remove_source_file() {
    let root = tempfile::tempdir().expect("tempdir");
    let source = write_file(root.path(), "sample.txt", "consume me");
    let output_dir = root.path().join("out");

    FileZipCompressor::new(source.clone(), output_dir.clone())
        .compress_and_remove_source()
        .expect("compress should succeed");

    assert!(!source.exists());
    assert!(output_dir.join("sample.zip").is_file());
}

#[test]
fn test_compress_should_fail_when_source_is_missing() {
    let root = tempfile::tempdir().expect("tempdir");
    let source = root.path().join("missing.txt");

    let error = FileZipCompressor::new(source, root.path().join("out"))
        .compress()
        .expect_err("missing source must fail");
    assert_eq!(error.kind(), ErrorKind::NotFound);
}

#[test]
fn test_compress_should_fail_when_source_is_a_directory() {
    let root = tempfile::tempdir().expect("tempdir");
    let source = root.path().join("as-dir");
    fs::create_dir(&source).expect("create source dir");

    let error = FileZipCompressor::new(source, root.path().join("out"))
        .compress()
        .expect_err("directory source must fail");
    assert_eq!(error.kind(), ErrorKind::InvalidInput);
}

#[cfg(unix)]
#[test]
fn test_compress_should_fail_when_source_is_a_symlink() {
    use std::os::unix::fs::symlink;

    let root = tempfile::tempdir().expect("tempdir");
    let target = write_file(root.path(), "real.txt", "data");
    let source = root.path().join("link.txt");
    symlink(&target, &source).expect("create symlink");

    let error = FileZipCompressor::new(source, root.path().join("out"))
        .compress()
        .expect_err("symlink source must fail");
    assert_eq!(error.kind(), ErrorKind::InvalidInput);
}

#[test]
fn test_compress_should_fail_when_output_is_a_directory() {
    let root = tempfile::tempdir().expect("tempdir");
    let source = write_file(root.path(), "sample.txt", "data");
    let output_dir = root.path().join("out");
    fs::create_dir(&output_dir).expect("create output dir");
    fs::create_dir(output_dir.join("sample.zip")).expect("create output dir entry");

    let error = FileZipCompressor::new(source, output_dir)
        .compress()
        .expect_err("directory output must fail");
    assert_eq!(error.kind(), ErrorKind::InvalidInput);
}
