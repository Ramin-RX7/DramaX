use super::{Alphabet, Cipher, CipherError, key_positions, repeat_key_transform};

/// Applies a repeating sequence of shifts defined by a text key.
/// The key advances only for characters in the selected alphabet.
#[derive(Clone)]
pub struct Vigenere {
    shifts: Vec<usize>,
    alphabet: Option<Alphabet>,
}

impl Vigenere {
    /// Creates a Vigenère cipher over ASCII letters with a case-insensitive key.
    /// The cipher preserves letter case and leaves other characters unchanged.
    ///
    /// # Errors
    ///
    /// Returns an error if `key` is empty or contains a non-ASCII-letter character.
    pub fn new(key: &str) -> Result<Self, CipherError> {
        Self::configured(key, None)
    }

    /// Creates a Vigenère cipher over a custom alphabet, matching characters exactly.
    /// Characters outside the alphabet are preserved as supplied.
    ///
    /// # Errors
    ///
    /// Returns an error if `key` is empty or contains a character outside `alphabet`.
    pub fn with_alphabet(key: &str, alphabet: Alphabet) -> Result<Self, CipherError> {
        Self::configured(key, Some(alphabet))
    }

    fn configured(key: &str, alphabet: Option<Alphabet>) -> Result<Self, CipherError> {
        let shifts = key_positions(key, alphabet.as_ref())?;
        Ok(Self { shifts, alphabet })
    }
}

impl Cipher for Vigenere {
    fn encrypt(&self, plaintext: &str) -> Result<String, CipherError> {
        Ok(repeat_key_transform(
            plaintext,
            self.alphabet.as_ref(),
            &self.shifts,
            |position, shift, _| position + shift,
        ))
    }

    fn decrypt(&self, ciphertext: &str) -> Result<String, CipherError> {
        Ok(repeat_key_transform(
            ciphertext,
            self.alphabet.as_ref(),
            &self.shifts,
            |position, shift, len| position + len - shift,
        ))
    }
}
