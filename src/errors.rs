use base64::DecodeError;
use std::fmt;
use std::fmt::write;
use std::io::Error;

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

impl From<CryptoError> for StorageError {
    fn from(error: CryptoError) -> Self {
        Self::Crypto(error)
    }
}

#[derive(Debug)]
pub enum StorageError {
    DirectoryNotFound,
    Io(std::io::Error),
    Serialization(serde_json::Error),
    Deserialization(serde_json::Error),
    InvalidFormat,
    UnsupportedVersion(u32),
    Crypto(CryptoError),
    Base64(base64::DecodeError),
    FileTooLarge,
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StorageError::DirectoryNotFound => {
                write!(f, "Failed to determine application directory")
            }
            StorageError::Io(error) => {
                write!(f, "I/O error: {error}")
            }
            StorageError::Serialization(error) => {
                write!(f, "Failed to serialize data. Error type {error}")
            }
            StorageError::Deserialization(error) => {
                write!(f, "Failed to deserialize data. Error type {error}")
            }
            StorageError::InvalidFormat => {
                write!(f, "Incorrect data structure or field length")
            }
            StorageError::UnsupportedVersion(version) => {
                write!(f, "Unsupported vault version: {version}")
            }
            StorageError::Crypto(error) => {
                write!(f, "Crypto error: {error}")
            }
            StorageError::Base64(error) => {
                write!(f, "Base error: {error}")
            }
            StorageError::FileTooLarge => {
                write!(f, "Maximum file size exceeded")
            }
        }
    }
}

impl std::error::Error for StorageError {}

impl From<std::io::Error> for StorageError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<base64::DecodeError> for StorageError {
    fn from(error: base64::DecodeError) -> Self {
        Self::Base64(error)
    }
}
