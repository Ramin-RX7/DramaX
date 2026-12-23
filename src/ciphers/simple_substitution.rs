use super::{ASCII_ALPHABET_LEN, Alphabet, Cipher, CipherError, key_positions, transform};

/// Replaces each character with the corresponding character from a permuted alphabet.
/// ASCII mode preserves letter case. Characters outside the alphabet pass through.
#[derive(Clone)]
pub struct SimpleSubstitution {
    forward: Vec<usize>,
    reverse: Vec<usize>,
    alphabet: Option<Alphabet>,
}

impl SimpleSubstitution {
    /// Creates a substitution over ASCII letters using a case-insensitive mapping key.
    ///
    /// # Errors
    ///
    /// Returns an error unless the mapping contains each ASCII letter exactly once.
    pub fn new(mapping: &str) -> Result<Self, CipherError> {
        Self::configured(mapping, None)
    }

    /// Creates a substitution over an exact-match custom alphabet.
    ///
    /// # Errors
    ///
    /// Returns an error unless the mapping contains each alphabet character exactly once.
    pub fn with_alphabet(mapping: &str, alphabet: Alphabet) -> Result<Self, CipherError> {
        Self::configured(mapping, Some(alphabet))
    }

    fn configured(mapping: &str, alphabet: Option<Alphabet>) -> Result<Self, CipherError> {
        let forward = key_positions(mapping, alphabet.as_ref())?;
        let alphabet_len = alphabet.as_ref().map_or(ASCII_ALPHABET_LEN, Alphabet::len);
        if forward.len() != alphabet_len {
            return Err(CipherError::InvalidKey(
                "substitution key must match the alphabet length".into(),
            ));
        }

        let mut used = vec![false; alphabet_len];
        for &position in &forward {
            if used[position] {
                return Err(CipherError::InvalidKey(
                    "substitution key must not repeat characters".into(),
                ));
            }
            used[position] = true;
        }

        Ok(Self::from_permutation(forward, alphabet))
    }

    pub(super) fn from_permutation(forward: Vec<usize>, alphabet: Option<Alphabet>) -> Self {
        let mut reverse = vec![0; forward.len()];
        for (position, &substitution) in forward.iter().enumerate() {
            reverse[substitution] = position;
        }
        Self {
            forward,
            reverse,
            alphabet,
        }
    }
}

impl Cipher for SimpleSubstitution {
    fn encrypt(&self, plaintext: &str) -> Result<String, CipherError> {
        Ok(transform(plaintext, self.alphabet.as_ref(), |position| {
            self.forward[position]
        }))
    }

    fn decrypt(&self, ciphertext: &str) -> Result<String, CipherError> {
        Ok(transform(ciphertext, self.alphabet.as_ref(), |position| {
            self.reverse[position]
        }))
    }
}
