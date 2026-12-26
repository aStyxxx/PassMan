mod file;

mod format;

mod path;

#[cfg(test)]
mod storage_tests;

use self::file::{ensure_app_dir, read_vault_file, write_vault_file};
use self::format::EncryptedVault;
use self::path::{app_dir, vault_path};
use crate::crypto::cipher::{decrypt, encrypt, generate_nonce};
use crate::crypto::kdf::{derive_key, generate_salt};
use crate::errors::StorageError;
use crate::models::vault::Vault;
use std::path::Path;
use zeroize::Zeroizing;

fn save_vault_to_path(
    vault: &Vault,
    master_password: &[u8],
    path: &Path,
) -> Result<(), StorageError> {
    let plaintext = Zeroizing::new(serde_json::to_vec(vault).map_err(StorageError::Serialization)?);

    let salt = generate_salt()?;
    let nonce = generate_nonce()?;
    let key = derive_key(master_password, &salt)?;

    let ciphertext = encrypt(&key, &nonce, &plaintext)?;

    let encrypted_vault = EncryptedVault::new(&salt, &nonce, &ciphertext);

    let data = serde_json::to_vec(&encrypted_vault).map_err(StorageError::Serialization)?;

    write_vault_file(path, &data)
}

pub fn save_vault(vault: &Vault, master_password: &[u8]) -> Result<(), StorageError> {
    let dir = app_dir()?;
    ensure_app_dir(&dir)?;

    let path = vault_path()?;

    save_vault_to_path(vault, master_password, &path)
}

fn load_vault_from_path(master_password: &[u8], path: &Path) -> Result<Vault, StorageError> {
    let data = read_vault_file(path)?;

    let encrypted_vault: EncryptedVault =
        serde_json::from_slice(&data).map_err(StorageError::Deserialization)?;

    let decoded = encrypted_vault.decode()?;

    let key = derive_key(master_password, &decoded.salt)?;

    let plaintext = decrypt(&key, &decoded.nonce, &decoded.ciphertext)?;

    let vault: Vault = serde_json::from_slice(&plaintext).map_err(StorageError::Deserialization)?;

    Ok(vault)
}

pub fn load_vault(master_password: &[u8]) -> Result<Vault, StorageError> {
    let path = vault_path()?;

    load_vault_from_path(master_password, &path)
}

pub fn vault_exists() -> Result<bool, StorageError> {
    let path = vault_path()?;

    file::vault_exists(&path)
}
