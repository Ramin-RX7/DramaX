use super::{ASCII_ALPHABET_LEN, Alphabet, Cipher, CipherError, transform};

/// Shifts letters by a fixed offset. The default alphabet preserves ASCII case
/// and leaves other characters unchanged.
#[derive(Clone, Debug)]
pub struct Caesar {
    shift: usize,
    alphabet_len: usize,
    alphabet: Option<Alphabet>,
}

impl Caesar {
    /// Creates a Caesar cipher over ASCII letters. Negative shifts move backward.
    pub fn new(shift: i64) -> Self {
        Self::configured(shift, None)
    }

    /// Creates a Caesar cipher over an ordered custom alphabet.
    /// Characters outside the alphabet are preserved as supplied.
    pub fn with_alphabet(shift: i64, alphabet: Alphabet) -> Self {
        Self::configured(shift, Some(alphabet))
    }

    fn configured(shift: i64, alphabet: Option<Alphabet>) -> Self {
        let alphabet_len = alphabet.as_ref().map_or(ASCII_ALPHABET_LEN, Alphabet::len);
        Self {
            shift: shift.rem_euclid(alphabet_len as i64) as usize,
            alphabet_len,
            alphabet,
        }
    }

    fn rotate(&self, text: &str, shift: usize) -> String {
        transform(text, self.alphabet.as_ref(), |position| {
            (position + shift) % self.alphabet_len
        })
    }
}

impl Cipher for Caesar {
    fn encrypt(&self, plaintext: &str) -> Result<String, CipherError> {
        Ok(self.rotate(plaintext, self.shift))
    }

    fn decrypt(&self, ciphertext: &str) -> Result<String, CipherError> {
        Ok(self.rotate(ciphertext, self.alphabet_len - self.shift))
    }
}
