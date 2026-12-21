use crate::errors::StorageError;
use std::path::PathBuf;

const APP_NAME: &str = "PassMan";
const VAULT_FILE_NAME: &str = "passwords.vault";

// pub(super) fn app_dir() -> Result<PathBuf, StorageError> {
pub fn app_dir() -> Result<PathBuf, StorageError> {
    let base_dir = dirs::data_local_dir().ok_or(StorageError::DirectoryNotFound)?;

    Ok(base_dir.join(APP_NAME))
}

// pub(super) fn vault_path() -> Result<PathBuf, StorageError> {
pub fn vault_path() -> Result<PathBuf, StorageError> {
    let vault_dir = app_dir()?;

    Ok(vault_dir.join(VAULT_FILE_NAME))
}
