use argon2::{  password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
                 Argon2};


pub fn hash_password(password: &str, salt: &str) -> Result<[u8; 32], argon2::Error>  {
    let argon2 = Argon2::default();
    let mut key = [0u8;32];
    argon2.hash_password_into(password.as_bytes(), salt.as_bytes(), &mut key).unwrap();
    Ok(key)
}
