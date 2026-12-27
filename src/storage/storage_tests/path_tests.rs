use crate::storage::path::{app_dir, vault_path};
use std::ffi::OsStr;

#[test]
fn test_app_dir() {
    let path = app_dir().unwrap();

    assert_eq!(path.file_name(), Some(OsStr::new("PassMan")));
}

#[test]
fn test_vault_path() {
    let path = vault_path().unwrap();

    assert_eq!(path.file_name(), Some(OsStr::new("passwords.vault")));
}

#[test]
fn test_vault_parent_directory() {
    let directory = app_dir().unwrap();
    let path = vault_path().unwrap();

    assert_eq!(path.parent(), Some(directory.as_path()));
}

#[test]
fn test_app_dir_is_absolute() {
    let directory = app_dir().unwrap();

    assert!(directory.is_absolute());
}
