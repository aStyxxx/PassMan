use crate::errors::StorageError;
use crate::storage::format::EncryptedVault;
use base64::{Engine as _, engine::general_purpose::STANDARD};

fn create_test_vault() -> EncryptedVault {
    let salt = [1u8; 16];
    let nonce = [2u8; 24];
    let ciphertext = vec![3u8; 64];

    EncryptedVault::new(&salt, &nonce, &ciphertext)
}

#[test]
fn test_encode_decode_roundtrip() {
    let vault = create_test_vault();

    let decode = vault.decode().unwrap();

    assert_eq!(decode.salt, [1u8; 16]);
    assert_eq!(decode.nonce, [2u8; 24]);
    assert_eq!(decode.ciphertext, vec![3u8; 64]);
}

#[test]
fn test_unsupported_version() {
    let mut vault = create_test_vault();

    vault.version = u32::MAX;

    assert!(matches!(
        vault.decode(),
        Err(StorageError::UnsupportedVersion(_))
    ));
}

#[test]
fn test_invalid_salt_length() {
    let mut vault = create_test_vault();

    vault.salt = STANDARD.encode([1u8; 15]);

    assert!(matches!(vault.decode(), Err(StorageError::InvalidFormat)));
}

#[test]
fn test_invalid_nonce_length() {
    let mut vault = create_test_vault();

    vault.nonce = STANDARD.encode([2u8; 325]);

    assert!(matches!(vault.decode(), Err(StorageError::InvalidFormat)));
}

#[test]
fn test_invalid_salt_base64() {
    let mut vault = create_test_vault();

    vault.salt = String::from("!!!invalid!!! ;)");

    assert!(matches!(vault.decode(), Err(StorageError::Base64(_))));
}

#[test]
fn test_invalid_nonce_base64() {
    let mut vault = create_test_vault();

    vault.nonce = String::from("lol again invalid ;)");

    assert!(matches!(vault.decode(), Err(StorageError::Base64(_))));
}

#[test]
fn test_invalid_ciphertext_base64() {
    let mut vault = create_test_vault();

    vault.ciphertext = String::from("and again invalid");

    assert!(matches!(vault.decode(), Err(StorageError::Base64(_))));
}

#[test]
fn test_empty_ciphertext() {
    let mut vault = create_test_vault();

    vault.ciphertext = STANDARD.encode([3u8; 0]);

    assert!(matches!(vault.decode(), Err(StorageError::InvalidFormat)));
}

#[test]
fn test_ciphertext_below_minimum_length() {
    let mut vault = create_test_vault();

    vault.ciphertext = STANDARD.encode([3u8; 15]);

    assert!(matches!(vault.decode(), Err(StorageError::InvalidFormat)));
}

#[test]
fn test_ciphertext_minimum_length() {
    let mut vault = create_test_vault();

    vault.ciphertext = STANDARD.encode([3u8; 16]);

    assert_eq!(vault.decode().unwrap().ciphertext, [3u8; 16]);
}

#[test]
fn test_ciphertext_above_minimum_length() {
    let mut vault = create_test_vault();

    vault.ciphertext = STANDARD.encode([3u8; 17]);

    assert!(vault.decode().is_ok());
}

#[test]
fn test_serialization_roundtrip() {
    let vault = create_test_vault();

    let json = serde_json::to_string(&vault).unwrap();

    let restored: EncryptedVault = serde_json::from_str(&json).unwrap();

    assert_eq!(vault.version, restored.version);
    assert_eq!(vault.salt, restored.salt);
    assert_eq!(vault.nonce, restored.nonce);
    assert_eq!(vault.ciphertext, restored.ciphertext);
}
