use passman::crypto::cipher::{decrypt, encrypt, generate_nonce};
use passman::crypto::kdf::{derive_key, generate_salt};
use passman::errors::CryptoError;
use zeroize::Zeroize;

#[test]
fn test_generate_nonce_length() {
    let nonce = generate_nonce().unwrap();
    assert_eq!(nonce.len(), 24);
}

#[test]
fn test_generate_nonce_randomness() {
    let nonce0 = generate_nonce().unwrap();
    let nonce1 = generate_nonce().unwrap();

    assert_ne!(nonce0, nonce1);
}

#[test]
fn test_encrypt_decrypt_roundtrip() {
    let nonce = generate_nonce().unwrap();

    let master_password = b"test_password";
    let salt = generate_salt().unwrap();
    let key = derive_key(master_password, &salt).unwrap();

    let plaintext = b"test_text";

    let ciphertext = encrypt(&key, &nonce, plaintext).unwrap();

    let decrypted = decrypt(&key, &nonce, &ciphertext).unwrap();

    assert_eq!(plaintext.as_slice(), decrypted.as_slice());
}

#[test]
fn test_encrypt_different_nonces() {
    let nonce0 = generate_nonce().unwrap();

    let master_password = b"test_password";
    let salt = generate_salt().unwrap();
    let key = derive_key(master_password, &salt).unwrap();

    let plaintext = b"test_text";

    let nonce1 = generate_nonce().unwrap();

    let ciphertext0 = encrypt(&key, &nonce0, plaintext).unwrap();
    let ciphertext1 = encrypt(&key, &nonce1, plaintext).unwrap();

    assert_ne!(ciphertext0, ciphertext1);
}

#[test]
fn test_decrypt_wrong_key() {
    let key0 = [42u8; 32];
    let key1 = [43u8; 32];

    let nonce = generate_nonce().unwrap();
    let plaintext = b"test_text";

    let ciphertext = encrypt(&key0, &nonce, plaintext).unwrap();

    let result = decrypt(&key1, &nonce, &ciphertext);

    assert!(matches!(result, Err(CryptoError::DecryptionFailed)));
}

#[test]
fn test_decrypt_wrong_nonce() {
    let key = [42u8; 32];

    let nonce0 = generate_nonce().unwrap();
    let nonce1 = generate_nonce().unwrap();

    let plaintext = b"test_text";

    let ciphertext = encrypt(&key, &nonce0, plaintext).unwrap();

    let result = decrypt(&key, &nonce1, &ciphertext);

    assert!(matches!(result, Err(CryptoError::DecryptionFailed)));
}

#[test]
fn test_decrypt_tampered_ciphertext() {
    let key = [42u8; 32];
    let nonce = generate_nonce().unwrap();
    let plaintext = b"test_text";

    let mut ciphertext = encrypt(&key, &nonce, plaintext).unwrap();

    ciphertext[0] ^= 0xFF;

    let result = decrypt(&key, &nonce, &ciphertext);

    assert!(matches!(result, Err(CryptoError::DecryptionFailed)));
}

#[test]
fn test_encrypt_empty_plaintext() {
    let key = [42u8; 32];
    let nonce = generate_nonce().unwrap();
    let plaintext = b"";

    let ciphertext = encrypt(&key, &nonce, plaintext).unwrap();

    let decrypted = decrypt(&key, &nonce, &ciphertext).unwrap();

    assert!(decrypted.is_empty());
}

#[test]
fn test_ciphertext_length() {
    let key = [42u8; 32];
    let nonce = generate_nonce().unwrap();
    let plaintext = b"test_text";

    let ciphertext = encrypt(&key, &nonce, plaintext).unwrap();

    assert_eq!(ciphertext.len(), plaintext.len() + 16); // plaintext is 9 bytes and Authentication tag is 16 bytes
    //as a result ciphertext length is 25 bytes
}

#[test]
fn test_decrypted_plaintext_zeroization() {
    let key = [42u8; 32];
    let nonce = generate_nonce().unwrap();
    let plaintext = b"test_text";
    let ciphertext = encrypt(&key, &nonce, plaintext).unwrap();

    let mut result = decrypt(&key, &nonce, &ciphertext).unwrap();

    assert_eq!(result.as_slice(), plaintext);

    result.zeroize();

    assert!(result.is_empty());
}

#[test]
fn test_decrypt_empty_ciphertext() {
    let key = [42u8; 32];
    let nonce = generate_nonce().unwrap();
    let ciphertext = b"";

    let result = decrypt(&key, &nonce, ciphertext);

    assert!(matches!(result, Err(CryptoError::DecryptionFailed)));
}

#[test]
fn test_decrypt_truncated_ciphertext() {
    let key = [42u8; 32];
    let nonce = generate_nonce().unwrap();
    let plaintext = b"test_text";

    let mut ciphertext = encrypt(&key, &nonce, plaintext).unwrap();

    ciphertext.truncate(ciphertext.len() - 5);

    let result = decrypt(&key, &nonce, &ciphertext);

    assert!(matches!(result, Err(CryptoError::DecryptionFailed)));
}
