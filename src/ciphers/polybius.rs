use super::square::{Square, plaintext_letters};
use super::{Cipher, CipherError};

/// Encodes letters as row-first digit pairs in a 5×5 square.
/// Plaintext is uppercased, J folds into I, and whitespace and ASCII punctuation are skipped.
#[derive(Clone, Default)]
pub struct Polybius {
    square: Square,
}

impl Polybius {
    /// Creates a Polybius cipher using the standard unkeyed square.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a Polybius cipher with a keyword followed by the remaining square letters.
    ///
    /// # Errors
    ///
    /// Returns an error for an empty keyword or a non-ASCII letter in the keyword.
    pub fn with_keyword(keyword: &str) -> Result<Self, CipherError> {
        Ok(Self {
            square: Square::with_keyword(keyword)?,
        })
    }
}

impl Cipher for Polybius {
    fn encrypt(&self, plaintext: &str) -> Result<String, CipherError> {
        let letters = plaintext_letters(plaintext)?;
        let mut ciphertext = String::new();
        for letter in letters {
            let (row, column) = self.square.coordinates(letter);
            ciphertext.push(char::from(b'1' + row as u8));
            ciphertext.push(char::from(b'1' + column as u8));
        }
        Ok(ciphertext)
    }

    fn decrypt(&self, ciphertext: &str) -> Result<String, CipherError> {
        let mut plaintext = String::new();
        let mut pending_row = None;

        for character in ciphertext
            .chars()
            .filter(|character| !character.is_whitespace())
        {
            if !('1'..='5').contains(&character) {
                return Err(CipherError::InvalidInput(
                    "Polybius coordinates must use digits 1 through 5".into(),
                ));
            }
            let coordinate = usize::from(character as u8 - b'1');
            if let Some(row) = pending_row.take() {
                plaintext.push(char::from(self.square.letter(row, coordinate)));
            } else {
                pending_row = Some(coordinate);
            }
        }

        if pending_row.is_some() {
            return Err(CipherError::InvalidInput(
                "Polybius ciphertext must contain complete coordinate pairs".into(),
            ));
        }
        Ok(plaintext)
    }
}
