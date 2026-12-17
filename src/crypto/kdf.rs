use crate::errors::CryptoError;
use argon2::{Algorithm, Argon2, Params, Version};
use rand::TryRng;
use rand::rngs::SysRng;
use zeroize::Zeroizing;

const MEMORY_COST: u32 = 64 * 1024;
const TIME_COST: u32 = 3;
const PARALLELISM: u32 = 4;
const KEY_LENGTH: usize = 32;

/// Generates a cryptographically secure random 16-byte salt.
///
/// # Errors
/// Returns `CryptoError::SaltGenerationFailed` if salt generation fails.
pub fn generate_salt() -> Result<[u8; 16], CryptoError> {
    let mut salt = [0u8; 16];
    SysRng
        .try_fill_bytes(&mut salt)
        .map_err(|_| CryptoError::SaltGenerationFailed)?;
    Ok(salt)
}

fn configure_argon2() -> Result<Argon2<'static>, CryptoError> {
    let params = Params::new(MEMORY_COST, TIME_COST, PARALLELISM, Some(KEY_LENGTH))
        .map_err(|_| CryptoError::Argon2ConfigurationFailed)?;

    Ok(Argon2::new(Algorithm::Argon2id, Version::V0x13, params))
}

/// Derives a 32-byte encryption key from a master password using Argon2id.
///
/// # Security
/// The returned key is automatically zeroized on drop.
/// Use a randomly generated salt.
///
/// # Errors
/// Returns `CryptoError::Argon2ConfigurationFailed` if configuration fails.
/// Returns `CryptoError::KeyDerivationFailed` if key derivation fails.
pub fn derive_key(
    master_password: &[u8],
    salt: &[u8; 16],
) -> Result<Zeroizing<[u8; 32]>, CryptoError> {
    let argon2 = configure_argon2().map_err(|_| CryptoError::Argon2ConfigurationFailed)?;
    let mut key = Zeroizing::new([0u8; KEY_LENGTH]);

    argon2
        .hash_password_into(master_password, salt, &mut *key)
        .map_err(|_| CryptoError::KeyDerivationFailed)?;

    Ok(key)
}
