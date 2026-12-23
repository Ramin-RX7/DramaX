use super::transposition::{permute, unpermute};
use super::{Cipher, CipherError};

/// Writes Unicode characters in a zigzag starting at the top rail.
/// All characters, including whitespace, participate in the transposition.
#[derive(Clone, Copy, Debug)]
pub struct RailFence {
    rails: usize,
}

impl RailFence {
    /// Creates a Rail Fence cipher with the specified number of rails.
    ///
    /// # Errors
    ///
    /// Returns an error for fewer than two rails.
    pub fn new(rails: usize) -> Result<Self, CipherError> {
        if rails < 2 {
            return Err(CipherError::InvalidKey(
                "rail fence requires at least two rails".into(),
            ));
        }
        Ok(Self { rails })
    }

    fn order(&self, length: usize) -> impl Iterator<Item = usize> {
        let mut rows = vec![Vec::new(); self.rails];
        let mut rail = 0;
        let mut descending = true;
        for position in 0..length {
            rows[rail].push(position);
            if rail == self.rails - 1 {
                descending = false;
            } else if rail == 0 {
                descending = true;
            }
            if descending {
                rail += 1;
            } else {
                rail -= 1;
            }
        }
        rows.into_iter().flatten()
    }
}

impl Cipher for RailFence {
    fn encrypt(&self, plaintext: &str) -> Result<String, CipherError> {
        let characters: Vec<_> = plaintext.chars().collect();
        if self.rails >= characters.len() {
            return Ok(plaintext.to_owned());
        }
        Ok(permute(&characters, self.order(characters.len())))
    }

    fn decrypt(&self, ciphertext: &str) -> Result<String, CipherError> {
        let characters: Vec<_> = ciphertext.chars().collect();
        if self.rails >= characters.len() {
            return Ok(ciphertext.to_owned());
        }
        Ok(unpermute(&characters, self.order(characters.len())))
    }
}
