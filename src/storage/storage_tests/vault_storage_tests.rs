use crate::errors::{CryptoError, StorageError};
use crate::models::entry::PasswordEntry;
use crate::models::vault::Vault;
use crate::storage::format::EncryptedVault;
use crate::storage::{load_vault_from_path, save_vault_to_path};
use std::fs;
use tempfile::tempdir;

#[test]
fn test_save_load_roundtrip() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("passwords.vault");
    let master_password = b"test password";

    let mut vault = Vault::new();

    let entry = PasswordEntry::new(
        String::from("GitHub"),
        String::from("test_user"),
        String::from("test_password"),
    );

    let id = entry.id();

    vault.add_entry(entry).unwrap();

    save_vault_to_path(&vault, master_password, &path).unwrap();

    let restored = load_vault_from_path(master_password, &path).unwrap();

    assert_eq!(restored.count(), 1);

    let restored_entry = restored.find_entry(id).unwrap();

    assert_eq!(restored_entry.service(), "GitHub");
    assert_eq!(restored_entry.username(), "test_user");
    assert_eq!(restored_entry.expose_password(), "test_password");
}

#[test]
fn test_save_load_empty_vault() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("passwords.vault");
    let master_password = b"test_master_password";

    let vault = Vault::new();

    save_vault_to_path(&vault, master_password, &path).unwrap();

    let restored = load_vault_from_path(master_password, &path).unwrap();

    assert_eq!(restored.count(), 0);
    assert!(restored.list_entries().is_empty());
}

#[test]
fn test_save_load_multiple_entries() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("passwords.vault");
    let master_password = b"test_master_password";

    let mut vault = Vault::new();

    let entries = [
        ("GitHub", "user1", "password1"),
        ("Google", "user2", "password2"),
        ("Discord", "user3", "password3"),
    ];

    for (service, username, password) in entries {
        let entry = PasswordEntry::new(
            service.to_string(),
            username.to_string(),
            password.to_string(),
        );

        vault.add_entry(entry).unwrap();
    }

    save_vault_to_path(&vault, master_password, &path).unwrap();

    let restored = load_vault_from_path(master_password, &path).unwrap();

    assert_eq!(restored.count(), entries.len());

    for original in vault.list_entries() {
        let restored_entry = restored.find_entry(original.id()).unwrap();

        assert_eq!(restored_entry.service(), original.service());
        assert_eq!(restored_entry.username(), original.username());
        assert_eq!(restored_entry.expose_password(), original.expose_password());
    }
}

#[test]
fn test_overwrite_existing_vault() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("passwords.vault");
    let master_password = b"test_master_password";

    let mut vault = Vault::new();

    let entry = PasswordEntry::new(
        String::from("GitHub"),
        String::from("test_user"),
        String::from("old_password"),
    );

    let id = entry.id();

    vault.add_entry(entry).unwrap();

    save_vault_to_path(&vault, master_password, &path).unwrap();

    vault
        .update_entry(
            id,
            String::from("Google"),
            String::from("new_user"),
            String::from("new_password"),
        )
        .unwrap();

    save_vault_to_path(&vault, master_password, &path).unwrap();

    let restored = load_vault_from_path(master_password, &path).unwrap();

    assert_eq!(restored.count(), 1);

    let restored_entry = restored.find_entry(id).unwrap();

    assert_eq!(restored_entry.service(), "Google");
    assert_eq!(restored_entry.username(), "new_user");
    assert_eq!(restored_entry.expose_password(), "new_password");
}

#[test]
fn test_save_load_unicode() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("passwords.vault");
    let master_password = "test майстер passw*&hgs".as_bytes();

    let mut vault = Vault::new();

    let entry = PasswordEntry::new(
        String::from("HiБанк"),
        String::from("Pлукmi_テスト"),
        String::from("П@р*ль🔥123!分"),
    );

    let id = entry.id();

    vault.add_entry(entry).unwrap();

    save_vault_to_path(&vault, master_password, &path).unwrap();

    let restored = load_vault_from_path(master_password, &path).unwrap();

    let restored_entry = restored.find_entry(id).unwrap();

    assert_eq!(restored_entry.service(), "HiБанк");
    assert_eq!(restored_entry.username(), "Pлукmi_テスト");
    assert_eq!(restored_entry.expose_password(), "П@р*ль🔥123!分");
}

#[test]
fn test_load_vault_wrong_password() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("passwords.vault");

    let vault = Vault::new();

    save_vault_to_path(&vault, b"correct_password", &path).unwrap();

    let result = load_vault_from_path(b"wrong_password", &path);

    assert!(matches!(
        result,
        Err(StorageError::Crypto(CryptoError::DecryptionFailed))
    ));
}

#[test]
fn test_no_plaintext_in_saved_file() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("passwords.vault");
    let master_password = b"unique_master_pasword_123";
    let mut vault = Vault::new();

    let entry = PasswordEntry::new(
        String::from("unique_service_123"),
        String::from("unique_user_123"),
        String::from("unique_password_123"),
    );

    vault.add_entry(entry).unwrap();

    save_vault_to_path(&vault, master_password, &path).unwrap();

    let content = fs::read_to_string(&path).unwrap();

    assert!(!content.contains("unique_service_123"));
    assert!(!content.contains("unique_user_123"));
    assert!(!content.contains("unique_password_123"));
    assert!(!content.contains("unique_master_password_123"));
}

#[test]
fn test_save_produces_different_ciphertext() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("passwords.vault");
    let master_password = b"test_master_password";

    let vault = Vault::new();

    save_vault_to_path(&vault, master_password, &path).unwrap();

    let first: EncryptedVault = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();

    save_vault_to_path(&vault, master_password, &path).unwrap();

    let second: EncryptedVault = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();

    assert_ne!(first.salt, second.salt);
    assert_ne!(first.nonce, second.nonce);
    assert_ne!(first.ciphertext, second.ciphertext);
}

#[test]
fn test_load_tampered_ciphertext() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("passwords.vault");
    let master_password = b"test_master_password";

    let vault = Vault::new();

    save_vault_to_path(&vault, master_password, &path).unwrap();

    let data = fs::read(&path).unwrap();

    let encrypted: EncryptedVault = serde_json::from_slice(&data).unwrap();

    let mut decoded = encrypted.decode().unwrap();

    decoded.ciphertext[0] ^= 1;

    let templated = EncryptedVault::new(&decoded.salt, &decoded.nonce, &decoded.ciphertext);

    let data = serde_json::to_vec(&templated).unwrap();

    fs::write(&path, data).unwrap();

    let result = load_vault_from_path(master_password, &path);

    assert!(matches!(
        result,
        Err(StorageError::Crypto(CryptoError::DecryptionFailed))
    ));
}

#[test]
fn test_load_nonexistent_vault() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("passwords.vault");

    let result = load_vault_from_path(b"test_password", &path);

    assert!(matches!(result, Err(StorageError::Io(error))
        if error.kind() == std::io::ErrorKind::NotFound
    ));
}

#[test]
fn test_load_corrupted_json() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("passwords.vault");

    fs::write(&path, b"{ invalid json }").unwrap();

    let result = load_vault_from_path(b"test_password", &path);

    assert!(matches!(result, Err(StorageError::Deserialization(_))));
}

#[test]
fn test_load_empty_file() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("passwords.vault");

    fs::write(&path, b"").unwrap();

    let result = load_vault_from_path(b"test_password", &path);

    assert!(matches!(result, Err(StorageError::Deserialization(_))));
}
