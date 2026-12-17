use passman::crypto::kdf::{derive_key, generate_salt};
use zeroize::Zeroize;

#[test]
fn test_generate_salt_randomness() {
    let salt1 = generate_salt().unwrap();
    let salt2 = generate_salt().unwrap();

    assert_ne!(salt1, salt2);
}

#[test]
fn test_generate_salt_length() {
    let salt_length = generate_salt().unwrap().len();

    assert_eq!(salt_length, 16);
}

#[test]
fn test_derive_key_length() {
    let master_password = b"test_password";
    let salt = generate_salt().unwrap();

    let key = derive_key(master_password, &salt);

    assert_eq!(key.unwrap().len(), 32);
}

#[test]
fn test_derive_key_deterministic() {
    let master_password = b"test_password";
    let salt = generate_salt().unwrap();

    let key1 = derive_key(master_password, &salt).unwrap();
    let key2 = derive_key(master_password, &salt).unwrap();

    assert_eq!(key1, key2);
}

#[test]
fn test_derive_key_different_passwords() {
    let master_password1 = b"test_password1";
    let master_password2 = b"test_password2";
    let salt = generate_salt().unwrap();

    let key1 = derive_key(master_password1, &salt).unwrap();
    let key2 = derive_key(master_password2, &salt).unwrap();

    assert_ne!(key1, key2);
}

#[test]
fn test_derive_key_different_salts() {
    let master_password = b"test_password";
    let salt1 = generate_salt().unwrap();
    let salt2 = generate_salt().unwrap();

    let key1 = derive_key(master_password, &salt1).unwrap();
    let key2 = derive_key(master_password, &salt2).unwrap();

    assert_ne!(key1, key2);
}

#[test]
fn test_derived_key_zeroization() {
    let master_password = b"test_password";
    let salt = generate_salt().unwrap();

    let mut key = derive_key(master_password, &salt).unwrap();

    assert_ne!(*key, [0u8; 32]);

    key.zeroize();

    assert_eq!(*key, [0u8; 32]);
}
