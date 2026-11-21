use crate::password::Password;
use chacha20poly1305::{aead::{Aead, AeadCore, Generate, Key, KeyInit}, Nonce, XChaCha20Poly1305, XNonce};
use getrandom;
use crate::argon_key::hash_password;
use std::collections::HashMap;
use hex::decode;
pub struct Vault {
    salt: [u8; 16],
    cipher:XChaCha20Poly1305,
    passwords: HashMap<String,Password>,
}

impl Vault {
    pub fn new(key: &str) -> Self {
        let mut salt = [0u8; 16];
        getrandom::fill(&mut salt);
        let key_enc = hash_password(key, &salt).unwrap();
        let cipher = XChaCha20Poly1305::new_from_slice(
           &key_enc).unwrap();
        Vault {salt: salt, cipher: cipher,passwords: HashMap::new() } }

    pub fn add_password(&mut self, name: &str,password: &str) {
        let nonce = XNonce::generate();
        let password_encrypted =  &self.encrypt(&nonce, password);
        let psw = Password::new(name.to_owned(), password_encrypted.to_owned(),
                                nonce).unwrap();
        self.passwords.insert(name.to_string(),psw); }

    pub fn get_password(&self, name: &str) -> String {
        let psw = self.passwords.get(name).unwrap();
        let psw_enc = psw.get_password();
        let nounce = psw.get_nonce();
        String::from_utf8(self.decrypt(&nounce, &decode(psw_enc).unwrap())).unwrap()
    }
    pub fn get_passwords(&self) -> Vec<Password> {self.passwords.values().cloned().collect() }
    fn encrypt(&self, nonce: &XNonce,password: &str) -> Vec<u8> {
        self.cipher.encrypt(nonce, password.as_bytes()).unwrap()
    }

    fn decrypt(&self, nonce: &XNonce,password: &[u8]) -> Vec<u8> {
        self.cipher.decrypt(nonce, password).unwrap()
    }
}


