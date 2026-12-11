use rust_practise::models::entry::PasswordEntry;
use rust_practise::models::vault::Vault;
use uuid::Uuid;

fn main() {
    let mut vault = Vault::new();

    let entry = PasswordEntry::new(
        String::from("Google"),
        String::from("example@gmail.com"),
        String::from("TestPassword123"),
    );

    let id = entry.id;

    // CREATE
    match vault.add_entry(entry) {
        Ok(()) => println!("Entry added successfully"),
        Err(e) => eprintln!("Failed to add entry: {:?}", e),
    }
    println!("Total entries: {}", vault.count());

    // READ
    match vault.find_entry(id) {
        Some(entry) => {
            println!("Found: {}", entry.service);
            println!("Username: {}", entry.username);
        }
        None => println!("Entry not found"),
    }

    // UPDATE
    match vault.update_entry(
        id,
        String::from("GitHub"),
        String::from("new_user"),
        String::from("NewPassword123"),
    ) {
        Ok(()) => println!("Entry updated successfully"),
        Err(error) => println!("Error: {:?}", error),
    }

    // Check updated entry
    if let Some(entry) = vault.find_entry(id) {
        println!("Updated service: {}", entry.service);
        println!("Updated username: {}", entry.username);
    }

    // DELETE
    match vault.delete_entry(id) {
        Ok(()) => println!("Entry deleted successfully"),
        Err(error) => println!("Error: {:?}", error),
    }

    println!("Total entries: {}", vault.count());

    // ERROR HANDLING
    match vault.delete_entry(Uuid::new_v4()) {
        Ok(()) => println!("Entry deleted"),
        Err(error) => println!("Error: {:?}", error),
    }
}
