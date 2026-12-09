use rust_practise::errors::VaultError;
use rust_practise::models::entry::PasswordEntry;
use rust_practise::models::vault::Vault;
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

    vault.add_entry(entry);

    assert_eq!(vault.count(), 1);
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
    let id = entry.id;
    vault.add_entry(entry);

    let result = vault.find_entry(id);

    assert!(result.is_some());
}

#[test]
fn test_find_nonexistent_entry() {
    let mut vault = Vault::new();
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
    let id = entry.id;
    vault.add_entry(entry);

    let result = vault.update_entry(
        id,
        String::from("GitHub"),
        String::from("new_user"),
        String::from("new_password"),
    );

    assert!(result.is_ok());

    let updated_entry = vault.find_entry(id).unwrap();

    assert_eq!(updated_entry.id, id);
    assert_eq!(updated_entry.service, "GitHub");
    assert_eq!(updated_entry.username, "new_user");
    assert_eq!(updated_entry.password, "new_password");
    assert_eq!(vault.count(), 1);
}
