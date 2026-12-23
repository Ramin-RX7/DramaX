use super::{ASCII_ALPHABET_LEN, Alphabet, Cipher, CipherError, key_positions, transform};

/// Plaintext Autokey extends its primer with plaintext letters as it works.
/// Characters outside the alphabet pass through without advancing the key.
#[derive(Clone)]
pub struct Autokey {
    primer: Vec<usize>,
    alphabet: Option<Alphabet>,
}

impl Autokey {
    /// Creates an Autokey cipher over ASCII letters with a case-insensitive primer.
    ///
    /// # Errors
    ///
    /// Returns an error for an empty primer or a non-ASCII letter in the primer.
    pub fn new(primer: &str) -> Result<Self, CipherError> {
        Self::configured(primer, None)
    }

    /// Creates an Autokey cipher over an exact-match custom alphabet.
    ///
    /// # Errors
    ///
    /// Returns an error for an empty primer or a primer character outside the alphabet.
    pub fn with_alphabet(primer: &str, alphabet: Alphabet) -> Result<Self, CipherError> {
        Self::configured(primer, Some(alphabet))
    }

    fn configured(primer: &str, alphabet: Option<Alphabet>) -> Result<Self, CipherError> {
        Ok(Self {
            primer: key_positions(primer, alphabet.as_ref())?,
            alphabet,
        })
    }

    fn apply(
        &self,
        text: &str,
        mut encode: impl FnMut(usize, usize, usize) -> (usize, usize),
    ) -> String {
        let alphabet_len = self
            .alphabet
            .as_ref()
            .map_or(ASCII_ALPHABET_LEN, Alphabet::len);
        let mut key = self.primer.clone();
        let mut cursor = 0;
        transform(text, self.alphabet.as_ref(), |position| {
            let (output, plaintext) = encode(position, key[cursor], alphabet_len);
            key[cursor] = plaintext;
            cursor = (cursor + 1) % key.len();
            output
        })
    }
}

impl Cipher for Autokey {
    fn encrypt(&self, plaintext: &str) -> Result<String, CipherError> {
        Ok(self.apply(plaintext, |position, shift, len| {
            ((position + shift) % len, position)
        }))
    }

    fn decrypt(&self, ciphertext: &str) -> Result<String, CipherError> {
        Ok(self.apply(ciphertext, |position, shift, len| {
            let plaintext = (position + len - shift) % len;
            (plaintext, plaintext)
        }))
    }
}
