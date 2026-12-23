use super::{ASCII_ALPHABET_LEN, Alphabet, Cipher, CipherError, ascii_position, transform};

/// Applies a repeating sequence of shifts defined by a text key.
/// The key advances only for characters in the selected alphabet.
#[derive(Clone)]
pub struct Vigenere {
    shifts: Vec<usize>,
    alphabet_len: usize,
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
        if key.is_empty() {
            return Err(CipherError::EmptyKey);
        }

        let shifts = key
            .chars()
            .map(|character| {
                let position = match &alphabet {
                    Some(alphabet) => alphabet.position(character),
                    None => ascii_position(character),
                };
                position.ok_or(CipherError::InvalidKeyCharacter(character))
            })
            .collect::<Result<_, _>>()?;

        let alphabet_len = alphabet.as_ref().map_or(ASCII_ALPHABET_LEN, Alphabet::len);
        Ok(Self {
            shifts,
            alphabet_len,
            alphabet,
        })
    }

    fn apply(&self, text: &str, map_position: impl Fn(usize, usize) -> usize) -> String {
        let mut key_index = 0;
        transform(text, self.alphabet.as_ref(), |position| {
            let shift = self.shifts[key_index];
            key_index = (key_index + 1) % self.shifts.len();
            map_position(position, shift) % self.alphabet_len
        })
    }
}

impl Cipher for Vigenere {
    fn encrypt(&self, plaintext: &str) -> Result<String, CipherError> {
        Ok(self.apply(plaintext, |position, shift| position + shift))
    }

    fn decrypt(&self, ciphertext: &str) -> Result<String, CipherError> {
        Ok(self.apply(ciphertext, |position, shift| {
            position + self.alphabet_len - shift
        }))
    }
}
