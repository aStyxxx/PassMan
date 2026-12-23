use super::path::{app_dir, vault_path};
use crate::errors::StorageError;
use std::fs;
use std::fs::File;
use std::io::{Read, Write};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::sync::mpsc::sync_channel;
use std::u64::MAX;
use tempfile::NamedTempFile;

const MAX_FILE_SIZE: u64 = 10 * 1024 * 1024;

pub(super) fn ensure_app_dir() -> Result<(), StorageError> {
    let dir = app_dir()?;

    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);

    #[cfg(unix)]
    builder.mode(0o700);

    builder.create(&dir)?;

    #[cfg(unix)]
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))?;

    Ok(())
}

pub(super) fn vault_exists() -> Result<bool, StorageError> {
    Ok(vault_path()?.try_exists()?)
}

pub(super) fn read_vault_file() -> Result<Vec<u8>, StorageError> {
    let file = File::open(vault_path()?)?;

    let mut buffer = Vec::new();

    file.take(MAX_FILE_SIZE + 1).read_to_end(&mut buffer)?;

    if buffer.len() as u64 > MAX_FILE_SIZE {
        return Err(StorageError::FileTooLarge);
    }

    Ok(buffer)
}

pub(super) fn write_vault_file(data: &[u8]) -> Result<(), StorageError> {
    if data.len() as u64 > MAX_FILE_SIZE {
        return Err(StorageError::FileTooLarge);
    }

    ensure_app_dir()?;

    let path = vault_path()?;
    let dir = app_dir()?;

    let mut temp_file = NamedTempFile::new_in(&dir)?;

    #[cfg(unix)]
    temp_file
        .as_file()
        .set_permissions(fs::Permissions::from_mode(0o600))?;

    temp_file.write_all(data)?;
    temp_file.as_file().sync_all()?;

    temp_file.persist(&path).map_err(|e| e.error)?;

    #[cfg(unix)]
    File::open(&dir)?.sync_all()?;

    Ok(())
}
