use super::entry::PasswordEntry;
use serde::{Deserialize, Serialize};
use crate::models::entry;

#[derive(Deserialize, Serialize)]
pub struct Vault{
    pub entries: Vec<PasswordEntry>,
}

impl Vault {
    pub fn new() -> Self {
        Self{
            entries: Vec::new(),
        }
    }

    pub fn add_entry(&mut self, entry: PasswordEntry){
        self.entries.push(entry);
    }

    pub fn list_entries(&self) -> &[PasswordEntry]{
        &self.entries
    }

    pub fn count(&self) -> usize {
        self.entries.len()
    }
}