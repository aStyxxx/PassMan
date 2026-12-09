#[derive(Debug)]
pub enum VaultError {
    EntryNotFound,
    EmptyService,
    EmptyUsername,
    EmptyPassword,
}
