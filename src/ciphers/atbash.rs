use super::{ASCII_ALPHABET_LEN, Cipher, CipherError, transform};

/// Reverses the ASCII alphabet, mapping A to Z, B to Y, and so on.
/// Case and all other characters are preserved.
#[derive(Clone, Copy, Debug, Default)]
pub struct Atbash;

impl Cipher for Atbash {
    fn encrypt(&self, plaintext: &str) -> Result<String, CipherError> {
        Ok(transform(plaintext, None, |position| {
            ASCII_ALPHABET_LEN - 1 - position
        }))
    }

    fn decrypt(&self, ciphertext: &str) -> Result<String, CipherError> {
        self.encrypt(ciphertext)
    }
}
