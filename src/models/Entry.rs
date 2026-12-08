use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
pub struct PasswordEntry {
    pub id: Uuid,
    pub service: String,
    pub username: String,
    pub password: String,
}

impl PasswordEntry {
    pub fn new(
        service: String,
        username: String,
        password: String,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            service,
            username,
            password,
        }
    }
}