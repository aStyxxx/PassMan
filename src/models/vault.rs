use super::entry::PasswordEntry;
use crate::errors::VaultError;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize, Serialize)]
pub struct Vault {
    entries: Vec<PasswordEntry>,
}

impl Vault {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub fn add_entry(&mut self, entry: PasswordEntry) -> Result<(), VaultError> {
        Self::validate_fields(
            &entry.service,
            &entry.username,
            &entry.password,
        )?;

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
        self.entries.iter().find(|entry| entry.id == id)
    }

    pub fn find_entry_mut(&mut self, id: Uuid) -> Option<&mut PasswordEntry> {
        self.entries.iter_mut().find(|entry| entry.id == id)
    }

    pub fn update_entry(
        &mut self,
        id: Uuid,
        service: String,
        username: String,
        password: String,
    ) -> Result<(), VaultError> {
        Self::validate_fields(&service, &username, &password)?;

        let entry = self.find_entry_mut(id).ok_or(VaultError::EntryNotFound)?;

        entry.service = service;
        entry.username = username;
        entry.password = password;

        Ok(())
    }

    pub fn delete_entry(&mut self, id: Uuid) -> Result<(), VaultError> {
        let index = self
            .entries
            .iter()
            .position(|entry| entry.id == id)
            .ok_or(VaultError::EntryNotFound)?;

        self.entries.remove(index);

        Ok(())
    }

    fn validate_fields(
        service: &str,
        username: &str,
        password: &str,
    ) -> Result<(), VaultError> {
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
