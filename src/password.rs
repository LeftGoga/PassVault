use crate::errors::PasswordError;
use chacha20poly1305::{aead::{Aead, AeadCore, Generate, Key, KeyInit}, Nonce, XChaCha20Poly1305, XNonce};
use hex;
use hybrid_array::{Array, sizes::U24};
pub struct Password {
    name: String,
    password: Vec<u8>,
    nonce: XNonce,
    cipher: XChaCha20Poly1305
}
impl Password {
    pub fn new(name: String, password: String) -> Result<Self, PasswordError> {
        if name.len() <= 0 {
            Err(PasswordError::InvalidName)?
        }
        if password.len() <= 0 {
            Err(PasswordError::InvalidPassword)?
        }
        let key = Key::<XChaCha20Poly1305>::generate();
        let cipher = XChaCha20Poly1305::new(&key);
        let nonce = XNonce::generate();
        let  encrypted_password = Self::encrypt(password, &nonce, &cipher)?;
        Ok(Self { name, password:encrypted_password , nonce , cipher})
    }
    pub fn get_name(&self) -> &str {
        &self.name
    }
    pub fn to_string(&self) -> Result<String, PasswordError> {
        let decrypted = self.decrypt()?;
        Ok(format!("{}:{}, {}, {}", self.name,
                hex::encode(&self.password),
                hex::encode(&self.nonce),
                decrypted))
    }
    fn encrypt(password: String,nonce:&XNonce, cipher: &XChaCha20Poly1305) -> Result<Vec<u8>, PasswordError> {
        Ok(cipher.encrypt(nonce, password.as_bytes())?)
}
    fn decrypt(&self) -> Result<String, PasswordError> {
        let deciphered = self.cipher.decrypt(&self.nonce, self.password.as_ref())?;
        String::from_utf8(deciphered).map_err(|_| PasswordError::EncryptionError)
    }
}


impl PartialEq for Password {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}
