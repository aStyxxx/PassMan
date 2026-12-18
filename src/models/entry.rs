use serde::{Deserialize, Serialize};
use uuid::Uuid;
use zeroize::Zeroizing;

#[derive(Serialize, Deserialize)]
pub struct PasswordEntry {
    id: Uuid,
    service: String,
    username: String,
    password: Zeroizing<String>,
}

impl PasswordEntry {
    pub fn new(service: String, username: String, password: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            service,
            username,
            password: Zeroizing::new(password),
        }
    }

    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn service(&self) -> &str {
        &self.service
    }

    pub fn username(&self) -> &str {
        &self.username
    }

    pub fn expose_password(&self) -> &str {
        &self.password
    }

    pub(super) fn update(
        &mut self,
        service: String,
        username: String,
        password: Zeroizing<String>,
    ) {
        self.service = service;
        self.username = username;
        self.password = password;
    }
}
