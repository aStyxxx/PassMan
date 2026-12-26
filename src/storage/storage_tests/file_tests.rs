use crate::errors::StorageError;
use crate::storage::file::MAX_FILE_SIZE;
use crate::storage::file::{ensure_app_dir, read_vault_file, vault_exists, write_vault_file};
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use tempfile::tempdir;

#[test]
fn test_ensure_app_dir() {
    let temp = tempdir().unwrap();
    let dir = temp.path().join("PassMan");

    ensure_app_dir(&dir).unwrap();

    assert!(dir.exists());
    assert!(dir.is_dir());
}

#[test]
fn test_ensure_app_dir_already_exists() {
    let temp = tempdir().unwrap();
    let dir = temp.path().join("PassMan");

    ensure_app_dir(&dir).unwrap();
    ensure_app_dir(&dir).unwrap();

    assert!(dir.is_dir());
}

#[test]
fn test_vault_exists_when_missing() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("passwords.vault");

    assert!(!vault_exists(&path).unwrap());
}

#[test]
fn test_vault_exists_when_present() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("passwords.vault");

    fs::write(&path, b"test data");

    assert!(vault_exists(&path).unwrap());
}

#[test]
fn test_write_vault_file() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("passwords.vault");
    let data = b"test data";

    write_vault_file(&path, data).unwrap();

    assert!(path.is_file());
    assert_eq!(fs::read(&path).unwrap(), data);
}

#[test]
fn test_read_vault_file() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("passwords.vault");
    let data = b"test data";

    fs::write(&path, data).unwrap();

    let result = read_vault_file(&path).unwrap();

    assert_eq!(result, data);
}

#[test]
fn test_write_read_roundtrip() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("passwords.vault");
    let data = vec![0, 1, 128, 254, 255];

    write_vault_file(&path, &data).unwrap();

    let result = read_vault_file(&path).unwrap();

    assert_eq!(result, data);
}

#[test]
fn test_overwrite_existing_vault() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("passwords.vault");

    write_vault_file(&path, b"old encrypted data").unwrap();
    write_vault_file(&path, b"new data").unwrap();

    let result = read_vault_file(&path).unwrap();

    assert_eq!(result, b"new data");
}

#[test]
fn test_read_nonexistent_file() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("passwords.vault");

    let result = read_vault_file(&path);

    assert!(
        matches!(result, Err(StorageError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound )
    );
}

#[test]
fn test_write_file_too_large() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("passwords.vault");

    let data = vec![0u8; MAX_FILE_SIZE as usize + 1];

    let result = write_vault_file(&path, &data);

    assert!(matches!(result, Err(StorageError::FileTooLarge)));
    assert!(!path.exists());
}

#[test]
fn test_read_file_too_large() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("passwords.vault");

    let data = vec![0u8; MAX_FILE_SIZE as usize + 1];

    fs::write(&path, &data).unwrap();

    let result = read_vault_file(&path);

    assert!(matches!(result, Err(StorageError::FileTooLarge)));
}

#[test]
fn test_file_at_max_size() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("passwords.vault");

    let data = vec![42u8; MAX_FILE_SIZE as usize];

    write_vault_file(&path, &data).unwrap();

    let result = read_vault_file(&path).unwrap();

    assert_eq!(result, data);
}

#[test]
fn test_failed_write_preserves_existing_file() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("passwords.vault");

    let original_data = b"original data";

    write_vault_file(&path, original_data).unwrap();

    let oversized_data = vec![0u8; MAX_FILE_SIZE as usize + 1];

    let result = write_vault_file(&path, &oversized_data);

    assert!(matches!(result, Err(StorageError::FileTooLarge)));

    let preserved_data = fs::read(&path).unwrap();

    assert_eq!(preserved_data, original_data);
}
#[cfg(unix)]
#[test]
fn test_file_permissions() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("passwords.vault");

    write_vault_file(&path, b"test data").unwrap();

    let metadata = fs::metadata(&path).unwrap();
    let permissions = metadata.permissions().mode() & 0o777;

    assert_eq!(permissions, 0o600);
}

#[cfg(unix)]
#[test]
fn test_directory_permissions() {
    let temp = tempdir().unwrap();
    let dir = temp.path().join("PassMan");

    ensure_app_dir(&dir).unwrap();

    let metadata = fs::metadata(&dir).unwrap();
    let permissions = metadata.permissions().mode() & 0o777;

    assert_eq!(permissions, 0o700);
}

#[test]
fn test_write_to_nonexistent_directory() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("nonexistent").join("passwords.vault");

    let result = write_vault_file(&path, b"test data");

    assert!(
        matches!(result, Err(StorageError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound)
    );

    assert!(!path.exists());
}

#[test]
fn test_ensure_app_dir_when_file_exists() {
    let temp = tempdir().unwrap();
    let dir = temp.path().join("PassMan");

    fs::write(&dir, b"existing file").unwrap();

    let result = ensure_app_dir(&dir);

    assert!(matches!(result, Err(StorageError::Io(_))));
    assert!(dir.is_file());
    assert_eq!(fs::read(&dir).unwrap(), b"existing file");
}

#[test]
fn test_write_read_empty_file() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("passwords.vault");

    write_vault_file(&path, b"").unwrap();

    let result = read_vault_file(&path).unwrap();

    assert!(path.is_file());
    assert!(result.is_empty());
}
