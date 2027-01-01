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

#[cfg(test)]
mod tests {
    use super::*;
    fn get_mock_password() -> Password {
        Password::new( String::from("mock_password"),
            vec![1, 2, 3, 4, 5, 6, 7, 8] ,
            XNonce::default()).unwrap()
    }

    #[test]
    fn test_name(){
        let psw = get_mock_password();
        assert_eq!("mock_password", psw.get_name());
    }
    #[test]
    fn test_password(){
        let psw = get_mock_password();
        assert_eq!(hex::encode(vec![1, 2, 3, 4, 5, 6, 7, 8].as_slice()), psw.get_password());
    }
    #[test]
    fn test_nonce(){
        let psw = get_mock_password();
        assert_eq!(&XNonce::default(), psw.get_nonce());
    }

    fn test_eq(){
        let psw_main = Password::new("mock_password".to_string(), vec![1, 2, 3, 4, 5, 6, 7, 8], XNonce::default()).unwrap();
        let psw_diffname_samecontent = Password::new("mock_password2".to_string(), vec![1, 2, 3, 4, 5, 6, 7, 8], XNonce::default()).unwrap();
        assert!(psw_main != psw_diffname_samecontent);
        let psw_samename_diffcontent = Password::new("mock_password".to_string(), vec![1, 2, 3, 4, 5, 6, 7, 9], XNonce::default()).unwrap();
        assert!(psw_main == psw_samename_diffcontent);
    }
}