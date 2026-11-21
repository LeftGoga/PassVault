use crate::errors::PasswordError;
use chacha20poly1305::{aead::{Aead, AeadCore, Generate, Key, KeyInit}, Nonce, XChaCha20Poly1305, XNonce};
use hex;
use hybrid_array::{Array, sizes::U24};
#[derive(Clone)]
pub struct Password {
    name: String,
    password: Vec<u8>,
    nonce: XNonce,
}
impl Password {
    pub fn new(name: String, password: Vec<u8>, nonce: XNonce) -> Result<Self, PasswordError> {
        if name.len() <= 0 {
            Err(PasswordError::InvalidName)?
        }
        if password.len() <= 0 {
            Err(PasswordError::InvalidPassword)?
        }
        Ok(Self { name, password , nonce })
    }
    pub fn get_name(&self) -> &str {
        &self.name
    }
    pub fn get_password(&self) -> String {hex::encode(self.password.as_slice())}
    pub fn get_nonce(&self) -> &XNonce {&self.nonce}

}


impl PartialEq for Password {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}
