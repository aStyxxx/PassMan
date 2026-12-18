use std::fmt;

#[derive(Debug)]
pub enum VaultError {
    EntryNotFound,
    EmptyService,
    EmptyUsername,
    EmptyPassword,
    DuplicateId,
}

impl fmt::Display for VaultError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VaultError::EntryNotFound => {
                write!(f, "Entry not found")
            }
            VaultError::EmptyService => {
                write!(f, "Service can not be empty")
            }
            VaultError::EmptyUsername => {
                write!(f, "Username can not be empty")
            }
            VaultError::EmptyPassword => {
                write!(f, "Password can not be empty")
            }
            VaultError::DuplicateId => {
                write!(f, "Entry ID already exists")
            }
        }
    }
}

impl std::error::Error for VaultError {}

/// Represents errors that may occur during cryptographic operations.
#[derive(Debug)]
pub enum CryptoError {
    SaltGenerationFailed,
    NonceGenerationFailed,
    KeyDerivationFailed,
    EncryptionFailed,
    DecryptionFailed,
    Argon2ConfigurationFailed,
}

impl fmt::Display for CryptoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CryptoError::SaltGenerationFailed => {
                write!(f, "Failed to generate salt")
            }
            CryptoError::NonceGenerationFailed => {
                write!(f, "Failed to generate nonce")
            }
            CryptoError::KeyDerivationFailed => {
                write!(f, "Failed to derive key")
            }
            CryptoError::EncryptionFailed => {
                write!(f, "Failed to encrypt")
            }
            CryptoError::DecryptionFailed => {
                write!(f, "Failed to decrypt")
            }
            CryptoError::Argon2ConfigurationFailed => {
                write!(f, "Failed to configure Argon2id")
            }
        }
    }
}
impl std::error::Error for CryptoError {}
