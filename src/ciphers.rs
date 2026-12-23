//! Classical ciphers for education and interoperability.

use std::collections::HashMap;
use std::{error::Error, fmt};

mod affine;
mod atbash;
mod autokey;
mod beaufort;
mod caesar;
mod columnar_transposition;
mod gronsfeld;
mod keyword;
mod playfair;
mod polybius;
mod rail_fence;
mod rot13;
mod simple_substitution;
mod square;
mod transposition;
mod vigenere;

pub use affine::Affine;
pub use atbash::Atbash;
pub use autokey::Autokey;
pub use beaufort::Beaufort;
pub use caesar::Caesar;
pub use columnar_transposition::ColumnarTransposition;
pub use gronsfeld::Gronsfeld;
pub use keyword::Keyword;
pub use playfair::Playfair;
pub use polybius::Polybius;
pub use rail_fence::RailFence;
pub use rot13::Rot13;
pub use simple_substitution::SimpleSubstitution;
pub use vigenere::Vigenere;

const ASCII_ALPHABET_LEN: usize = 26;

/// A configured text cipher, including any key and alphabet it needs.
pub trait Cipher {
    /// Encrypts the supplied plaintext according to this cipher's text rules.
    fn encrypt(&self, plaintext: &str) -> Result<String, CipherError>;

    /// Decrypts the supplied ciphertext according to this cipher's text rules.
    fn decrypt(&self, ciphertext: &str) -> Result<String, CipherError>;
}

/// An error constructing or using a text cipher.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CipherError {
    /// A custom alphabet contains no characters.
    EmptyAlphabet,
    /// A character occurs more than once in the custom alphabet.
    DuplicateAlphabetCharacter(char),
    /// A cipher requires a nonempty key.
    EmptyKey,
    /// A character in the key does not belong to the selected alphabet.
    InvalidKeyCharacter(char),
    /// The key does not satisfy the cipher's structural requirements.
    InvalidKey(String),
    /// The input text violates a requirement of the configured cipher.
    InvalidInput(String),
}

impl fmt::Display for CipherError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyAlphabet => {
                formatter.write_str("alphabet must contain at least one character")
            }
            Self::DuplicateAlphabetCharacter(character) => {
                write!(
                    formatter,
                    "alphabet contains duplicate character {character:?}"
                )
            }
            Self::EmptyKey => formatter.write_str("key must contain at least one character"),
            Self::InvalidKeyCharacter(character) => {
                write!(
                    formatter,
                    "key character {character:?} is outside the alphabet"
                )
            }
            Self::InvalidKey(message) => write!(formatter, "invalid cipher key: {message}"),
            Self::InvalidInput(message) => write!(formatter, "invalid cipher input: {message}"),
        }
    }
}

impl Error for CipherError {}

/// An ordered set of unique Unicode characters matched exactly, including case.
#[derive(Clone, Debug)]
pub struct Alphabet {
    characters: Vec<char>,
    positions: HashMap<char, usize>,
}

impl Alphabet {
    /// Creates an alphabet in the order given by `symbols`.
    ///
    /// # Errors
    ///
    /// Returns an error if `symbols` is empty or contains a repeated character.
    pub fn new(symbols: &str) -> Result<Self, CipherError> {
        if symbols.is_empty() {
            return Err(CipherError::EmptyAlphabet);
        }

        let mut characters = Vec::new();
        let mut positions = HashMap::new();
        for character in symbols.chars() {
            if positions.insert(character, characters.len()).is_some() {
                return Err(CipherError::DuplicateAlphabetCharacter(character));
            }
            characters.push(character);
        }
        Ok(Self {
            characters,
            positions,
        })
    }

    fn len(&self) -> usize {
        self.characters.len()
    }

    fn position(&self, character: char) -> Option<usize> {
        self.positions.get(&character).copied()
    }
}

fn ascii_position(character: char) -> Option<usize> {
    if character.is_ascii_alphabetic() {
        Some(usize::from(character.to_ascii_lowercase() as u8 - b'a'))
    } else {
        None
    }
}

fn key_positions(key: &str, alphabet: Option<&Alphabet>) -> Result<Vec<usize>, CipherError> {
    if key.is_empty() {
        return Err(CipherError::EmptyKey);
    }

    key.chars()
        .map(|character| {
            let position = match alphabet {
                Some(alphabet) => alphabet.position(character),
                None => ascii_position(character),
            };
            position.ok_or(CipherError::InvalidKeyCharacter(character))
        })
        .collect()
}

fn transform(
    text: &str,
    alphabet: Option<&Alphabet>,
    mut map_position: impl FnMut(usize) -> usize,
) -> String {
    let mut output = String::with_capacity(text.len());

    if let Some(alphabet) = alphabet {
        output.extend(
            text.chars()
                .map(|character| match alphabet.position(character) {
                    Some(position) => alphabet.characters[map_position(position)],
                    None => character,
                }),
        );
    } else {
        output.extend(
            text.chars()
                .map(|character| match ascii_position(character) {
                    Some(position) => {
                        let base = if character.is_ascii_uppercase() {
                            b'A'
                        } else {
                            b'a'
                        };
                        char::from(base + map_position(position) as u8)
                    }
                    None => character,
                }),
        );
    }

    output
}

fn repeat_key_transform(
    text: &str,
    alphabet: Option<&Alphabet>,
    key: &[usize],
    mut operation: impl FnMut(usize, usize, usize) -> usize,
) -> String {
    let alphabet_len = alphabet.map_or(ASCII_ALPHABET_LEN, Alphabet::len);
    let mut key_index = 0;
    transform(text, alphabet, |position| {
        let shift = key[key_index];
        key_index = (key_index + 1) % key.len();
        operation(position, shift, alphabet_len) % alphabet_len
    })
}
