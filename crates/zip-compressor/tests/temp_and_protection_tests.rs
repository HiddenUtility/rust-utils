use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use zip_compressor::{DirectoryZipCompressor, FileZipCompressor};

#[cfg(unix)]
fn chmod(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("chmod");
}

#[test]
fn test_compress_should_remove_preexisting_temp_file() {
    let root = tempfile::tempdir().expect("tempdir");
    let source = root.path().join("sample.txt");
    fs::write(&source, b"content").expect("write source");
    let output_dir = root.path().join("out");
    fs::create_dir(&output_dir).expect("create output dir");
    fs::write(output_dir.join("sample.zip.temp"), b"stale temp")
        .expect("write stale temp");

    FileZipCompressor::new(source, output_dir.clone())
        .compress()
        .expect("compress should succeed");

    assert!(!output_dir.join("sample.zip.temp").exists());
    assert!(output_dir.join("sample.zip").is_file());
}

#[test]
fn test_compress_success_should_leave_no_temp_file() {
    let root = tempfile::tempdir().expect("tempdir");
    let target = root.path().join("target");
    fs::create_dir(&target).expect("create target");
    fs::write(target.join("a.txt"), b"data").expect("write file");
    let zip_path = root.path().join("out").join("archive.zip");

    DirectoryZipCompressor::new(target, zip_path.clone())
        .compress()
        .expect("compress should succeed");

    assert!(zip_path.is_file());
    assert!(!zip_path.with_file_name("archive.zip.temp").exists());
}

#[cfg(unix)]
#[test]
fn test_compress_failure_should_preserve_existing_zip_and_source() {
    let root = tempfile::tempdir().expect("tempdir");
    let target = root.path().join("target");
    fs::create_dir(&target).expect("create target");
    fs::write(target.join("ok.txt"), b"readable").expect("write ok");
    let blocked = target.join("blocked.txt");
    fs::write(&blocked, b"unreadable").expect("write blocked");
    chmod(&blocked, 0o000);

    let zip_path = root.path().join("archive.zip");
    let original = b"pre-existing zip payload";
    fs::write(&zip_path, original).expect("write existing zip");

    let error = DirectoryZipCompressor::new(target.clone(), zip_path.clone())
        .compress()
        .expect_err("unreadable file must fail compression");
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);

    assert_eq!(fs::read(&zip_path).expect("read existing zip"), original);
    assert!(target.join("ok.txt").is_file());
    assert!(blocked.is_file());
    assert!(!zip_path.with_file_name("archive.zip.temp").exists());
    chmod(&blocked, 0o644);
}

#[cfg(unix)]
#[test]
fn test_compress_and_remove_source_should_keep_zip_when_removal_fails() {
    let root = tempfile::tempdir().expect("tempdir");
    let source_dir = root.path().join("src");
    fs::create_dir(&source_dir).expect("create source dir");
    let source = source_dir.join("sample.txt");
    fs::write(&source, b"payload").expect("write source");
    let output_dir = root.path().join("out");
    chmod(&source_dir, 0o500);

    let error = FileZipCompressor::new(source.clone(), output_dir.clone())
        .compress_and_remove_source()
        .expect_err("removal must fail without write permission");

    chmod(&source_dir, 0o755);
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);
    assert!(output_dir.join("sample.zip").is_file());
    assert!(source.is_file());
}

#[test]
fn test_compress_and_remove_source_should_keep_zip_on_compression_failure() {
    let root = tempfile::tempdir().expect("tempdir");
    let source = root.path().join("missing.txt");
    let output_dir = root.path().join("out");

    let error = FileZipCompressor::new(source, output_dir.clone())
        .compress_and_remove_source()
        .expect_err("missing source must fail");

    assert_eq!(error.kind(), ErrorKind::NotFound);
    assert!(!output_dir.join("sample.zip").exists());
}
