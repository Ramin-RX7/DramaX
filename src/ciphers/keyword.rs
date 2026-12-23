use super::{ASCII_ALPHABET_LEN, Alphabet, Cipher, CipherError, SimpleSubstitution, key_positions};

/// Uses a keyword to create a substitution alphabet, then appends the unused characters.
/// ASCII mode preserves case. Characters outside the alphabet pass through.
#[derive(Clone)]
pub struct Keyword(SimpleSubstitution);

impl Keyword {
    /// Creates a keyword substitution over ASCII letters, ignoring case in the key.
    ///
    /// # Errors
    ///
    /// Returns an error for an empty keyword or a keyword containing a non-ASCII letter.
    pub fn new(keyword: &str) -> Result<Self, CipherError> {
        Self::configured(keyword, None)
    }

    /// Creates a keyword substitution over an exact-match custom alphabet.
    ///
    /// # Errors
    ///
    /// Returns an error for an empty keyword or a key character outside the alphabet.
    pub fn with_alphabet(keyword: &str, alphabet: Alphabet) -> Result<Self, CipherError> {
        Self::configured(keyword, Some(alphabet))
    }

    fn configured(keyword: &str, alphabet: Option<Alphabet>) -> Result<Self, CipherError> {
        let key = key_positions(keyword, alphabet.as_ref())?;
        let alphabet_len = alphabet.as_ref().map_or(ASCII_ALPHABET_LEN, Alphabet::len);
        let mut seen = vec![false; alphabet_len];
        let mut forward = Vec::with_capacity(alphabet_len);

        for position in key.into_iter().chain(0..alphabet_len) {
            if !seen[position] {
                seen[position] = true;
                forward.push(position);
            }
        }

        Ok(Self(SimpleSubstitution::from_permutation(
            forward, alphabet,
        )))
    }
}

impl Cipher for Keyword {
    fn encrypt(&self, plaintext: &str) -> Result<String, CipherError> {
        self.0.encrypt(plaintext)
    }

    fn decrypt(&self, ciphertext: &str) -> Result<String, CipherError> {
        self.0.decrypt(ciphertext)
    }
}
