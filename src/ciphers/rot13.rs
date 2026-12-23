use super::{Caesar, Cipher, CipherError};

/// Rotates ASCII letters by 13 places. Case and all other characters are preserved.
#[derive(Clone, Copy, Debug, Default)]
pub struct Rot13;

impl Cipher for Rot13 {
    fn encrypt(&self, plaintext: &str) -> Result<String, CipherError> {
        Caesar::new(13).encrypt(plaintext)
    }

    fn decrypt(&self, ciphertext: &str) -> Result<String, CipherError> {
        self.encrypt(ciphertext)
    }
}
