use argon2::{Algorithm, Argon2, Params, Version};
use rand::TryRng;
use rand::rngs::SysRng;

const MEMORY_COST: u32 = 64 * 1024;
const TIME_COST: u32 = 3;
const PARALLELISM: u32 = 4;
const KEY_LENGTH: usize = 32;

pub fn generate_salt() -> Result<[u8; 16], <SysRng as TryRng>::Error> {
    let mut salt = [0u8; 16];
    SysRng.try_fill_bytes(&mut salt)?;
    Ok(salt)
}

fn configure_argon2() -> Result<Argon2<'static>, argon2::Error> {
    let params = Params::new(MEMORY_COST, TIME_COST, PARALLELISM, Some(KEY_LENGTH))?;

    Ok(Argon2::new(Algorithm::Argon2id, Version::V0x13, params))
}

pub fn derive_key(master_password: &[u8], salt: &[u8; 16]) -> Result<[u8; 32], argon2::Error> {
    let argon2 = configure_argon2()?;
    let mut key = [0u8; KEY_LENGTH];

    argon2.hash_password_into(master_password, salt, &mut key,)?;

    Ok(key)
}
