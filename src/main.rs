mod models;

use models::entry::PasswordEntry;
use models::vault::Vault;

fn main() {
    let mut vault = Vault::new();

    let entry = PasswordEntry::new(
        String::from("Google"),
        String::from("example@gmail.com"),
        String::from("TestPassword123"),
    );

    vault.add_entry(entry);

    println!("Total entries: {}", vault.count());

    for entry in vault.list_entries() {
        println!("Service: {}", entry.service);
    }
}