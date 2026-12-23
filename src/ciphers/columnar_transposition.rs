use super::transposition::{permute, unpermute};
use super::{Cipher, CipherError, key_positions};

/// Uses an incomplete grid with columns read in keyword order.
/// All Unicode characters participate, and the final row is never padded.
#[derive(Clone, Debug)]
pub struct ColumnarTransposition {
    columns: Vec<usize>,
}

impl ColumnarTransposition {
    /// Creates a transposition using an ASCII-letter keyword.
    /// Key order ignores case and breaks repeated-letter ties from left to right.
    ///
    /// # Errors
    ///
    /// Returns an error for an empty keyword or a non-ASCII letter in the keyword.
    pub fn new(keyword: &str) -> Result<Self, CipherError> {
        let key = key_positions(keyword, None)?;
        let mut columns: Vec<_> = (0..key.len()).collect();
        columns.sort_unstable_by_key(|&column| (key[column], column));
        Ok(Self { columns })
    }

    fn order(&self, length: usize) -> impl Iterator<Item = usize> + '_ {
        let width = self.columns.len();
        self.columns
            .iter()
            .flat_map(move |&column| (column..length).step_by(width))
    }
}

impl Cipher for ColumnarTransposition {
    fn encrypt(&self, plaintext: &str) -> Result<String, CipherError> {
        let characters: Vec<_> = plaintext.chars().collect();
        Ok(permute(&characters, self.order(characters.len())))
    }

    fn decrypt(&self, ciphertext: &str) -> Result<String, CipherError> {
        let characters: Vec<_> = ciphertext.chars().collect();
        Ok(unpermute(&characters, self.order(characters.len())))
    }
}
