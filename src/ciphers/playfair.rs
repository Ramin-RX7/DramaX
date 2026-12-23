use super::square::{SIDE, Square, plaintext_letters};
use super::{Cipher, CipherError};

/// Encrypts letter pairs using a keyed 5×5 square.
/// Plaintext is uppercased, J folds into I, and whitespace and ASCII punctuation are skipped.
/// X separates repeated letters and pads the last pair, with Q used when the letter is X.
/// Decryption preserves filler letters.
#[derive(Clone)]
pub struct Playfair {
    square: Square,
}

impl Playfair {
    /// Creates a Playfair square from a keyword followed by the unused letters.
    ///
    /// # Errors
    ///
    /// Returns an error for an empty keyword or a non-ASCII letter in the keyword.
    pub fn new(keyword: &str) -> Result<Self, CipherError> {
        Ok(Self {
            square: Square::with_keyword(keyword)?,
        })
    }

    fn transform_pair(&self, first: u8, second: u8, shift: usize, output: &mut String) {
        let (first_row, first_column) = self.square.coordinates(first);
        let (second_row, second_column) = self.square.coordinates(second);
        let (left, right) = if first_row == second_row {
            (
                self.square.letter(first_row, (first_column + shift) % SIDE),
                self.square
                    .letter(second_row, (second_column + shift) % SIDE),
            )
        } else if first_column == second_column {
            (
                self.square.letter((first_row + shift) % SIDE, first_column),
                self.square
                    .letter((second_row + shift) % SIDE, second_column),
            )
        } else {
            (
                self.square.letter(first_row, second_column),
                self.square.letter(second_row, first_column),
            )
        };
        output.push(char::from(left));
        output.push(char::from(right));
    }
}

impl Cipher for Playfair {
    fn encrypt(&self, plaintext: &str) -> Result<String, CipherError> {
        let letters = plaintext_letters(plaintext)?;
        let mut ciphertext = String::with_capacity(letters.len());
        let mut index = 0;

        while let Some(&first) = letters.get(index) {
            index += 1;
            let second = match letters.get(index) {
                Some(&next) if next != first => {
                    index += 1;
                    next
                }
                _ if first == b'X' => b'Q',
                _ => b'X',
            };
            self.transform_pair(first, second, 1, &mut ciphertext);
        }
        Ok(ciphertext)
    }

    fn decrypt(&self, ciphertext: &str) -> Result<String, CipherError> {
        let mut plaintext = String::with_capacity(ciphertext.len());
        let mut pending_letter = None;

        for character in ciphertext.chars() {
            if character.is_whitespace() && pending_letter.is_none() {
                continue;
            }

            let character = character.to_ascii_uppercase();
            if !character.is_ascii_uppercase() || character == 'J' {
                return Err(CipherError::InvalidInput("Playfair ciphertext requires letter pairs from the square, with whitespace allowed between pairs".into()));
            }
            let letter = character as u8;
            if let Some(first) = pending_letter.take() {
                if first == letter {
                    return Err(CipherError::InvalidInput(
                        "Playfair ciphertext pairs must contain different letters".into(),
                    ));
                }
                self.transform_pair(first, letter, SIDE - 1, &mut plaintext);
            } else {
                pending_letter = Some(letter);
            }
        }

        if pending_letter.is_some() {
            return Err(CipherError::InvalidInput(
                "Playfair ciphertext must contain complete letter pairs".into(),
            ));
        }
        Ok(plaintext)
    }
}
