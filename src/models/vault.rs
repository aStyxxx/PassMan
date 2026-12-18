use super::entry::PasswordEntry;
use crate::errors::VaultError;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use zeroize::Zeroizing;

#[derive(Deserialize, Serialize)]
#[serde(try_from = "RawVault")]
pub struct Vault {
    entries: Vec<PasswordEntry>,
}

#[derive(Deserialize)]
struct RawVault {
    entries: Vec<PasswordEntry>,
}

impl Vault {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub fn add_entry(&mut self, entry: PasswordEntry) -> Result<(), VaultError> {
        Self::validate_fields(entry.service(), entry.username(), entry.expose_password())?;

        if self.find_entry(entry.id()).is_some() {
            return Err(VaultError::DuplicateId);
        }

        self.entries.push(entry);

        Ok(())
    }

    pub fn list_entries(&self) -> &[PasswordEntry] {
        &self.entries
    }

    pub fn count(&self) -> usize {
        self.entries.len()
    }

    pub fn find_entry(&self, id: Uuid) -> Option<&PasswordEntry> {
        self.entries.iter().find(|entry| entry.id() == id)
    }

    fn find_entry_mut(&mut self, id: Uuid) -> Option<&mut PasswordEntry> {
        self.entries.iter_mut().find(|entry| entry.id() == id)
    }

    pub fn update_entry(
        &mut self,
        id: Uuid,
        service: String,
        username: String,
        password: String,
    ) -> Result<(), VaultError> {
        let password = Zeroizing::new(password);

        Self::validate_fields(&service, &username, &password)?;

        let entry = self.find_entry_mut(id).ok_or(VaultError::EntryNotFound)?;

        entry.update(service, username, password);

        Ok(())
    }

    pub fn delete_entry(&mut self, id: Uuid) -> Result<(), VaultError> {
        let index = self
            .entries
            .iter()
            .position(|entry| entry.id() == id)
            .ok_or(VaultError::EntryNotFound)?;

        self.entries.remove(index);

        Ok(())
    }

    fn validate_fields(service: &str, username: &str, password: &str) -> Result<(), VaultError> {
        if service.trim().is_empty() {
            return Err(VaultError::EmptyService);
        }

        if username.trim().is_empty() {
            return Err(VaultError::EmptyUsername);
        }

        if password.trim().is_empty() {
            return Err(VaultError::EmptyPassword);
        }

        Ok(())
    }
}

impl Default for Vault {
    fn default() -> Self {
        Self::new()
    }
}

impl TryFrom<RawVault> for Vault {
    type Error = VaultError;

    fn try_from(raw: RawVault) -> Result<Self, Self::Error> {
        let mut vault = Vault::new();

        for entry in raw.entries {
            vault.add_entry(entry)?;
        }

        Ok(vault)
    }
}
