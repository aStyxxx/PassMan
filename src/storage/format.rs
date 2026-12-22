use crate::errors::StorageError;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};

const VAULT_VERSION: u32 = 1;

// after test uncomment

#[derive(Serialize, Deserialize)]
pub(super) struct EncryptedVault {
    pub(super) version: u32,
    pub(super) salt: String,
    pub(super) nonce: String,
    pub(super) ciphertext: String,
}

pub(super) struct DecodedVault {
    pub(super) salt: [u8; 16],
    pub(super) nonce: [u8; 24],
    pub(super) ciphertext: Vec<u8>,
}

impl EncryptedVault {
    pub fn new(salt: &[u8; 16], nonce: &[u8; 24], ciphertext: &[u8]) -> Self {
        Self {
            version: VAULT_VERSION,
            salt: STANDARD.encode(salt),
            nonce: STANDARD.encode(nonce),
            ciphertext: STANDARD.encode(ciphertext),
        }
    }

    pub fn decode(&self) -> Result<DecodedVault, StorageError> {
        if self.version != VAULT_VERSION {
            return Err(StorageError::UnsupportedVersion(self.version));
        }

        let salt = STANDARD
            .decode(&self.salt)?
            .try_into()
            .map_err(|_| StorageError::InvalidFormat)?;

        let nonce = STANDARD
            .decode(&self.nonce)?
            .try_into()
            .map_err(|_| StorageError::InvalidFormat)?;

        let ciphertext = STANDARD.decode(&self.ciphertext)?;

        if ciphertext.len() < 16 {
            return Err(StorageError::InvalidFormat);
        }

        Ok(DecodedVault {
            salt,
            nonce,
            ciphertext,
        })
    }
}
