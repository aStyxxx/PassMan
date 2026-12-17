use crate::errors::CryptoError;
use chacha20poly1305::XChaCha20Poly1305;
use chacha20poly1305::aead::{Aead, KeyInit};
use rand::TryRng;
use rand::rngs::SysRng;
use zeroize::Zeroizing;

const NONCE_LENGTH: usize = 24;

/// Generates a cryptographically secure random 24-byte nonce.
///
/// # Errors
/// Returns `CryptoError::NonceGenerationFailed` if nonce generation fails.
pub fn generate_nonce() -> Result<[u8; 24], CryptoError> {
    let mut nonce = [0u8; NONCE_LENGTH];
    SysRng
        .try_fill_bytes(&mut nonce)
        .map_err(|_| CryptoError::NonceGenerationFailed)?;
    Ok(nonce)
}

/// Encrypts plaintext using XChaCha20-Poly1305.
///
/// # Security
/// Never reuse a nonce with the same key.
///
/// # Errors
/// Returns `CryptoError::EncryptionFailed` if encryption fails.
pub fn encrypt(key: &[u8; 32], nonce: &[u8; 24], plaintext: &[u8]) -> Result<Vec<u8>, CryptoError> {
    let cipher = XChaCha20Poly1305::new(key.into());
    let ciphertext = cipher
        .encrypt(nonce.into(), plaintext)
        .map_err(|_| CryptoError::EncryptionFailed)?;
    Ok(ciphertext)
}

/// Decrypts and authenticates ciphertext using XChaCha20-Poly1305.
///
/// # Security
/// The returned plaintext buffer is automatically zeroized on drop.
///
/// # Errors
/// Returns `CryptoError::DecryptionFailed` if authentication
/// or decryption fails.
pub fn decrypt(
    key: &[u8; 32],
    nonce: &[u8; 24],
    ciphertext: &[u8],
) -> Result<Zeroizing<Vec<u8>>, CryptoError> {
    let cipher = XChaCha20Poly1305::new(key.into());
    let plaintext = Zeroizing::new(
        cipher
            .decrypt(nonce.into(), ciphertext)
            .map_err(|_| CryptoError::DecryptionFailed)?,
    );
    Ok(plaintext)
}
