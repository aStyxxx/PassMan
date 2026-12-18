use passman::errors::VaultError;
use passman::models::entry::PasswordEntry;
use passman::models::vault::Vault;
use uuid::Uuid;

#[test]
fn test_new_vault() {
    let vault = Vault::new();

    assert_eq!(vault.count(), 0);
}

#[test]
fn test_add_entry() {
    let mut vault = Vault::new();

    let entry = PasswordEntry::new(
        String::from("Google"),
        String::from("test_user"),
        String::from("test_password"),
    );

    vault.add_entry(entry).unwrap();

    assert_eq!(vault.count(), 1);
}

#[test]
fn test_add_empty_service() {
    let mut vault = Vault::new();
    let entry = PasswordEntry::new(
        String::from(""),
        String::from("user"),
        String::from("password"),
    );

    let result = vault.add_entry(entry);

    assert!(matches!(result, Err(VaultError::EmptyService)));
    assert_eq!(vault.count(), 0);
}

#[test]
fn test_add_empty_user() {
    let mut vault = Vault::new();
    let entry = PasswordEntry::new(
        String::from("GitHub"),
        String::from(""),
        String::from("password"),
    );

    let result = vault.add_entry(entry);

    assert!(matches!(result, Err(VaultError::EmptyUsername)));
    assert_eq!(vault.count(), 0);
}

#[test]
fn test_add_empty_password() {
    let mut vault = Vault::new();
    let entry = PasswordEntry::new(
        String::from("GitHub"),
        String::from("user"),
        String::from(""),
    );

    let result = vault.add_entry(entry);

    assert!(matches!(result, Err(VaultError::EmptyPassword)));
    assert_eq!(vault.count(), 0);
}

#[test]
fn test_delete_nonexistent_entry() {
    let mut vault = Vault::new();
    let id = Uuid::new_v4();

    let result = vault.delete_entry(id);

    assert!(matches!(result, Err(VaultError::EntryNotFound)));
}

#[test]
fn test_find_entry() {
    let mut vault = Vault::new();
    let entry = PasswordEntry::new(
        String::from("Google"),
        String::from("test_user"),
        String::from("test_password"),
    );
    let id = entry.id();
    vault.add_entry(entry).unwrap();

    let result = vault.find_entry(id);

    assert!(result.is_some());
}

#[test]
fn test_find_nonexistent_entry() {
    let vault = Vault::new();
    let id = Uuid::new_v4();

    let result = vault.find_entry(id);

    assert!(result.is_none());
}

#[test]
fn test_update_entry() {
    let mut vault = Vault::new();
    let entry = PasswordEntry::new(
        String::from("Google"),
        String::from("test_user_old"),
        String::from("test_password_old"),
    );
    let id = entry.id();
    vault.add_entry(entry).unwrap();

    let result = vault.update_entry(
        id,
        String::from("GitHub"),
        String::from("new_user"),
        String::from("new_password"),
    );

    assert!(result.is_ok());

    let updated_entry = vault.find_entry(id).unwrap();

    assert_eq!(updated_entry.id(), id);
    assert_eq!(updated_entry.service(), "GitHub");
    assert_eq!(updated_entry.username(), "new_user");
    assert_eq!(updated_entry.expose_password(), "new_password");
    assert_eq!(vault.count(), 1);
}

#[test]
fn test_delete_entry() {
    let mut vault = Vault::new();
    let entry = PasswordEntry::new(
        String::from("Google"),
        String::from("test_user_old"),
        String::from("test_password_old"),
    );
    let id = entry.id();
    vault.add_entry(entry).unwrap();

    assert_eq!(vault.count(), 1);

    let result = vault.delete_entry(id);

    assert!(result.is_ok());
    assert_eq!(vault.count(), 0);
    assert!(vault.find_entry(id).is_none());
}

#[test]
fn test_update_nonexistent_entry() {
    let mut vault = Vault::new();
    let id = Uuid::new_v4();

    let result = vault.update_entry(
        id,
        String::from("GitHub"),
        String::from("new_user"),
        String::from("new_password"),
    );

    assert!(matches!(result, Err(VaultError::EntryNotFound)));
    assert_eq!(vault.count(), 0);
}

#[test]
fn test_list_entries() {
    let mut vault = Vault::new();
    let entry = PasswordEntry::new(
        String::from("GitHub"),
        String::from("new_user"),
        String::from("new_password"),
    );
    let id = entry.id();
    vault.add_entry(entry).unwrap();

    let result = vault.list_entries();

    assert_eq!(result.len(), 1);
    assert_eq!(result[0].id(), id);
    assert_eq!(result[0].service(), "GitHub");
    assert_eq!(result[0].username(), "new_user");
    assert_eq!(result[0].expose_password(), "new_password");
}

#[test]
fn test_update_empty_service() {
    let mut vault = Vault::new();
    let entry = PasswordEntry::new(
        String::from("GitHub"),
        String::from("user"),
        String::from("password"),
    );
    let id = entry.id();
    vault.add_entry(entry).unwrap();

    let result = vault.update_entry(
        id,
        String::from(""),
        String::from("new_user"),
        String::from("new_password"),
    );

    assert!(matches!(result, Err(VaultError::EmptyService)));
}

#[test]
fn test_update_empty_username() {
    let mut vault = Vault::new();
    let entry = PasswordEntry::new(
        String::from("GitHub"),
        String::from("user"),
        String::from("password"),
    );
    let id = entry.id();
    vault.add_entry(entry).unwrap();

    let result = vault.update_entry(
        id,
        String::from("GitHub"),
        String::from(""),
        String::from("new_password"),
    );

    assert!(matches!(result, Err(VaultError::EmptyUsername)));
}

#[test]
fn test_update_empty_password() {
    let mut vault = Vault::new();
    let entry = PasswordEntry::new(
        String::from("GitHub"),
        String::from("user"),
        String::from("password"),
    );
    let id = entry.id();
    vault.add_entry(entry).unwrap();

    let result = vault.update_entry(
        id,
        String::from("GitHub"),
        String::from("new_user"),
        String::from(""),
    );

    assert!(matches!(result, Err(VaultError::EmptyPassword)));
}

#[test]
fn test_failed_update_preserves_entry() {
    let mut vault = Vault::new();
    let entry = PasswordEntry::new(
        String::from("GitHub"),
        String::from("user"),
        String::from("password"),
    );
    let id = entry.id();
    vault.add_entry(entry).unwrap();

    let result = vault.update_entry(
        id,
        String::from("Google"),
        String::from(""),
        String::from("new_password"),
    );

    assert!(matches!(result, Err(VaultError::EmptyUsername)));

    let entry = vault.find_entry(id).unwrap();

    assert_eq!(entry.service(), "GitHub");
    assert_eq!(entry.username(), "user");
    assert_eq!(entry.expose_password(), "password");
}

#[test]
fn test_add_duplicate_id() {
    let mut vault = Vault::new();

    let entry = PasswordEntry::new(
        String::from("Google"),
        String::from("test_user"),
        String::from("test_password"),
    );

    let serialized = serde_json::to_string(&entry).unwrap();
    let duplicate: PasswordEntry = serde_json::from_str(&serialized).unwrap();

    assert_eq!(entry.id(), duplicate.id());

    vault.add_entry(entry).unwrap();

    let result = vault.add_entry(duplicate);

    assert!(matches!(result, Err(VaultError::DuplicateId)));
    assert_eq!(vault.count(), 1);
}

#[test]
fn test_vault_serialization_roundtrip() {
    let mut vault = Vault::new();

    let entry = PasswordEntry::new(
        String::from("Google"),
        String::from("user"),
        String::from("password"),
    );

    let id = entry.id();
    vault.add_entry(entry).unwrap();

    let serialized = serde_json::to_string(&vault).unwrap();
    let restored: Vault = serde_json::from_str(&serialized).unwrap();

    assert_eq!(restored.count(), 1);

    let entry = restored.find_entry(id).unwrap();

    assert_eq!(entry.service(), "Google");
    assert_eq!(entry.username(), "user");
    assert_eq!(entry.expose_password(), "password");
}

#[test]
fn test_deserialize_duplicate_id() {
    let entry = PasswordEntry::new(
        String::from("Google"),
        String::from("user"),
        String::from("password"),
    );
    let json = serde_json::json!({"entries": [&entry, &entry]});

    let result = serde_json::from_value::<Vault>(json);

    assert!(result.is_err());
}

#[test]
fn test_deserialize_invalid_fields() {
    for field in ["service", "username", "password"] {
        let mut json = serde_json::json!({"entries" : [{
            "id":Uuid::new_v4(),
            "service": "Google",
            "username": "user",
            "password": "password",
        }]});

        json["entries"][0][field] = " ".into();

        let result = serde_json::from_value::<Vault>(json);

        assert!(result.is_err(), "Invalid field accepted: {field}");
    }
}
