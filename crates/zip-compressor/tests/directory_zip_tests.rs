use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use zip_compressor::DirectoryZipCompressor;

fn make_tree(root: &Path) -> PathBuf {
    let target = root.join("target");
    fs::create_dir_all(target.join("sub")).expect("create tree");
    fs::write(target.join("a.txt"), b"alpha").expect("write a.txt");
    fs::write(target.join("b.txt"), b"beta").expect("write b.txt");
    fs::write(target.join("sub").join("c.txt"), b"gamma").expect("write c.txt");
    target
}

fn zip_entries(zip_path: &Path) -> Vec<String> {
    let file = fs::File::open(zip_path).expect("open zip");
    let mut archive = zip::ZipArchive::new(file).expect("read zip archive");
    let mut names: Vec<String> = (0..archive.len())
        .map(|index| archive.by_index(index).expect("entry").name().to_string())
        .collect();
    names.sort();
    names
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
fn test_compress_should_store_directory_tree_with_root() {
    let root = tempfile::tempdir().expect("tempdir");
    let target = make_tree(root.path());
    let zip_path = root.path().join("out").join("archive.zip");

    DirectoryZipCompressor::new(target, zip_path.clone())
        .compress()
        .expect("compress should succeed");

    assert_eq!(
        zip_entries(&zip_path),
        vec![
            "target/".to_string(),
            "target/a.txt".to_string(),
            "target/b.txt".to_string(),
            "target/sub/".to_string(),
            "target/sub/c.txt".to_string()
        ]
    );
    assert_eq!(zip_entry_bytes(&zip_path, "target/sub/c.txt"), b"gamma");
}

#[test]
fn test_compress_should_handle_multiple_levels() {
    let root = tempfile::tempdir().expect("tempdir");
    let target = root.path().join("data");
    fs::create_dir_all(target.join("l1").join("l2")).expect("create levels");
    fs::write(target.join("l1").join("l2").join("deep.txt"), b"deep").expect("write deep");

    let zip_path = root.path().join("data.zip");
    DirectoryZipCompressor::new(target.clone(), zip_path.clone())
        .compress()
        .expect("compress should succeed");

    let entries = zip_entries(&zip_path);
    assert!(entries.contains(&"data/l1/".to_string()));
    assert!(entries.contains(&"data/l1/l2/".to_string()));
    assert_eq!(zip_entry_bytes(&zip_path, "data/l1/l2/deep.txt"), b"deep");
}

#[test]
fn test_compress_should_include_empty_directories() {
    let root = tempfile::tempdir().expect("tempdir");
    let target = root.path().join("target");
    fs::create_dir_all(target.join("empty").join("deeper")).expect("create empty dirs");

    let zip_path = root.path().join("empty.zip");
    DirectoryZipCompressor::new(target, zip_path.clone())
        .compress()
        .expect("compress should succeed");

    let entries = zip_entries(&zip_path);
    assert!(entries.contains(&"target/".to_string()));
    assert!(entries.contains(&"target/empty/".to_string()));
    assert!(entries.contains(&"target/empty/deeper/".to_string()));
}

#[test]
fn test_compress_should_stream_large_file() {
    let mut payload = Vec::with_capacity(4 * 1024 * 1024);
    let mut state: u64 = 0x2545F4914F6CDD1D;
    for _ in 0..payload.capacity() {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        payload.push((state >> 33) as u8);
    }

    let root = tempfile::tempdir().expect("tempdir");
    let target = root.path().join("target");
    fs::create_dir(&target).expect("create target");
    fs::write(target.join("large.bin"), &payload).expect("write large file");

    let zip_path = root.path().join("large.zip");
    DirectoryZipCompressor::new(target, zip_path.clone())
        .compress()
        .expect("compress should succeed");

    assert_eq!(zip_entry_bytes(&zip_path, "target/large.bin"), payload);
    let zip_size = fs::metadata(&zip_path).expect("stat zip").len() as usize;
    assert!(zip_size < payload.len(), "deflate should compress repetitive data");
}

#[test]
fn test_compress_should_keep_source_directory() {
    let root = tempfile::tempdir().expect("tempdir");
    let target = make_tree(root.path());

    DirectoryZipCompressor::new(target.clone(), root.path().join("out.zip"))
        .compress()
        .expect("compress should succeed");

    assert!(target.join("a.txt").is_file());
    assert!(target.join("sub").join("c.txt").is_file());
}

#[test]
fn test_compress_and_remove_source_should_remove_directory() {
    let root = tempfile::tempdir().expect("tempdir");
    let target = make_tree(root.path());
    let zip_path = root.path().join("out.zip");

    DirectoryZipCompressor::new(target.clone(), zip_path.clone())
        .compress_and_remove_source()
        .expect("compress should succeed");

    assert!(!target.exists());
    assert!(zip_path.is_file());
}

#[test]
fn test_compress_should_fail_when_directory_is_missing() {
    let root = tempfile::tempdir().expect("tempdir");

    let error = DirectoryZipCompressor::new(root.path().join("missing"), root.path().join("out.zip"))
        .compress()
        .expect_err("missing source must fail");
    assert_eq!(error.kind(), ErrorKind::NotFound);
}

#[test]
fn test_compress_should_fail_when_source_is_a_file() {
    let root = tempfile::tempdir().expect("tempdir");
    let source = root.path().join("file.txt");
    fs::write(&source, b"data").expect("write file");

    let error = DirectoryZipCompressor::new(source, root.path().join("out.zip"))
        .compress()
        .expect_err("file source must fail");
    assert_eq!(error.kind(), ErrorKind::InvalidInput);
}

#[cfg(unix)]
#[test]
fn test_compress_should_fail_when_source_is_a_symlink() {
    use std::os::unix::fs::symlink;

    let root = tempfile::tempdir().expect("tempdir");
    let real = root.path().join("real");
    fs::create_dir(&real).expect("create real");
    fs::write(real.join("a.txt"), b"data").expect("write file");
    let link = root.path().join("link");
    symlink(&real, &link).expect("create symlink");

    let error = DirectoryZipCompressor::new(link, root.path().join("out.zip"))
        .compress()
        .expect_err("symlink source must fail");
    assert_eq!(error.kind(), ErrorKind::InvalidInput);
}

#[test]
fn test_compress_should_fail_when_output_is_inside_source() {
    let root = tempfile::tempdir().expect("tempdir");
    let target = make_tree(root.path());

    let error = DirectoryZipCompressor::new(
        target.clone(),
        target.join("archive.zip"),
    )
    .compress()
    .expect_err("output inside source must fail");
    assert_eq!(error.kind(), ErrorKind::InvalidInput);
    assert!(!target.join("archive.zip").exists());
}

#[test]
fn test_compress_should_fail_when_output_is_a_directory() {
    let root = tempfile::tempdir().expect("tempdir");
    let target = make_tree(root.path());
    let zip_path = root.path().join("out.zip");
    fs::create_dir(&zip_path).expect("create output dir");

    let error = DirectoryZipCompressor::new(target, zip_path.clone())
        .compress()
        .expect_err("directory output must fail");
    assert_eq!(error.kind(), ErrorKind::InvalidInput);
    assert!(zip_path.is_dir());
}

#[cfg(unix)]
#[test]
fn test_compress_should_ignore_symlinked_entries() {
    use std::os::unix::fs::symlink;

    let root = tempfile::tempdir().expect("tempdir");
    let target = root.path().join("target");
    fs::create_dir(&target).expect("create target");
    fs::write(target.join("real.txt"), b"kept").expect("write real");

    let outside = root.path().join("outside");
    fs::create_dir(&outside).expect("create outside");
    fs::write(outside.join("secret.txt"), b"secret").expect("write outside file");

    symlink(target.join("real.txt"), target.join("file_link.txt")).expect("file link");
    symlink(&outside, target.join("dir_link")).expect("dir link");

    let zip_path = root.path().join("out.zip");
    DirectoryZipCompressor::new(target, zip_path.clone())
        .compress()
        .expect("compress should succeed");

    let entries = zip_entries(&zip_path);
    assert!(entries.contains(&"target/real.txt".to_string()));
    assert!(!entries.iter().any(|name| name.contains("file_link")));
    assert!(!entries.iter().any(|name| name.contains("dir_link")));
    assert!(!entries.iter().any(|name| name.contains("secret")));
}
