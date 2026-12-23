use super::{Alphabet, Cipher, CipherError, key_positions, repeat_key_transform};

/// Standard Beaufort subtracts each text position from the repeating key position.
/// Characters outside the alphabet are preserved and do not advance the key.
#[derive(Clone)]
pub struct Beaufort {
    key: Vec<usize>,
    alphabet: Option<Alphabet>,
}

impl Beaufort {
    /// Creates Beaufort over ASCII letters, preserving case and ignoring case in the key.
    ///
    /// # Errors
    ///
    /// Returns an error for an empty key or a non-ASCII letter in the key.
    pub fn new(key: &str) -> Result<Self, CipherError> {
        Self::configured(key, None)
    }

    /// Creates Beaufort over an exact-match custom alphabet.
    ///
    /// # Errors
    ///
    /// Returns an error for an empty key or a key character outside the alphabet.
    pub fn with_alphabet(key: &str, alphabet: Alphabet) -> Result<Self, CipherError> {
        Self::configured(key, Some(alphabet))
    }

    fn configured(key: &str, alphabet: Option<Alphabet>) -> Result<Self, CipherError> {
        Ok(Self {
            key: key_positions(key, alphabet.as_ref())?,
            alphabet,
        })
    }
}

impl Cipher for Beaufort {
    fn encrypt(&self, plaintext: &str) -> Result<String, CipherError> {
        Ok(repeat_key_transform(
            plaintext,
            self.alphabet.as_ref(),
            &self.key,
            |position, shift, len| shift + len - position,
        ))
    }

    fn decrypt(&self, ciphertext: &str) -> Result<String, CipherError> {
        self.encrypt(ciphertext)
    }
}
