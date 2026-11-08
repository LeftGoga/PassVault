#[derive(Debug)]
pub enum PasswordError {
    InvalidName,
    InvalidPassword,
    EncryptionError,
}
    impl From<chacha20poly1305::aead::Error> for PasswordError {
        fn from(_: chacha20poly1305::aead::Error) -> Self { PasswordError::EncryptionError }
}
