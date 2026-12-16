use chacha20poly1305::XChaCha20Poly1305;
use chacha20poly1305::aead::{Aead, KeyInit};
use rand::TryRng;
use rand::rngs::SysRng;

const NONCE_LENGTH: usize = 24;

pub fn generate_nonce() -> Result<[u8; 24], <SysRng as TryRng>::Error> {
    let mut nonce = [0u8; NONCE_LENGTH];
    SysRng.try_fill_bytes(&mut nonce)?;
    Ok(nonce)
}

pub fn encrypt(
    key: &[u8; 32],
    nonce: &[u8; 24],
    plaintext: &[u8],
) -> Result<Vec<u8>, chacha20poly1305::Error> {
    let cipher = XChaCha20Poly1305::new(key.into());
    let ciphertext = cipher.encrypt(nonce.into(), plaintext)?;
    Ok(ciphertext)
}

pub fn decrypt(
    key: &[u8; 32],
    nonce: &[u8; 24],
    ciphertext: &[u8],
) -> Result<Vec<u8>, chacha20poly1305::Error> {
    let cipher = XChaCha20Poly1305::new(key.into());
    let plaintext = cipher.decrypt(nonce.into(), ciphertext)?;
    Ok(plaintext)
}
