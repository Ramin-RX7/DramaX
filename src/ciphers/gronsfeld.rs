use super::{Alphabet, Cipher, CipherError, repeat_key_transform};

/// Repeats decimal key digits as alphabet shifts.
/// Characters outside the alphabet pass through without advancing the key.
#[derive(Clone)]
pub struct Gronsfeld {
    key: Vec<usize>,
    alphabet: Option<Alphabet>,
}

impl Gronsfeld {
    /// Creates Gronsfeld over ASCII letters, preserving case.
    ///
    /// # Errors
    ///
    /// Returns an error if the key is empty or contains a non-ASCII digit.
    pub fn new(key: &str) -> Result<Self, CipherError> {
        Self::configured(key, None)
    }

    /// Creates Gronsfeld over an exact-match custom alphabet.
    ///
    /// # Errors
    ///
    /// Returns an error if the key is empty or contains a non-ASCII digit.
    pub fn with_alphabet(key: &str, alphabet: Alphabet) -> Result<Self, CipherError> {
        Self::configured(key, Some(alphabet))
    }

    fn configured(key: &str, alphabet: Option<Alphabet>) -> Result<Self, CipherError> {
        if key.is_empty() {
            return Err(CipherError::EmptyKey);
        }
        let key = key
            .chars()
            .map(|digit| {
                digit
                    .to_digit(10)
                    .map(|value| value as usize)
                    .ok_or(CipherError::InvalidKeyCharacter(digit))
            })
            .collect::<Result<_, _>>()?;
        Ok(Self { key, alphabet })
    }
}

impl Cipher for Gronsfeld {
    fn encrypt(&self, plaintext: &str) -> Result<String, CipherError> {
        Ok(repeat_key_transform(
            plaintext,
            self.alphabet.as_ref(),
            &self.key,
            |position, shift, _| position + shift,
        ))
    }

    fn decrypt(&self, ciphertext: &str) -> Result<String, CipherError> {
        Ok(repeat_key_transform(
            ciphertext,
            self.alphabet.as_ref(),
            &self.key,
            |position, shift, len| position + len - (shift % len),
        ))
    }
}
