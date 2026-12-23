use super::CipherError;

pub(super) const SIDE: usize = 5;
const STANDARD: [u8; SIDE * SIDE] = *b"ABCDEFGHIKLMNOPQRSTUVWXYZ";

#[derive(Clone)]
pub(super) struct Square {
    letters: [u8; SIDE * SIDE],
    positions: [usize; 26],
}

impl Default for Square {
    fn default() -> Self {
        Self::from_letters(STANDARD)
    }
}

impl Square {
    pub(super) fn with_keyword(keyword: &str) -> Result<Self, CipherError> {
        if keyword.is_empty() {
            return Err(CipherError::EmptyKey);
        }
        let key = keyword
            .chars()
            .map(|character| {
                square_letter(character).ok_or(CipherError::InvalidKeyCharacter(character))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut letters = STANDARD;
        let mut seen = [false; 26];
        let mut length = 0;
        for letter in key.into_iter().chain(STANDARD) {
            let slot = &mut seen[usize::from(letter - b'A')];
            if !*slot {
                *slot = true;
                letters[length] = letter;
                length += 1;
            }
        }
        Ok(Self::from_letters(letters))
    }

    fn from_letters(letters: [u8; SIDE * SIDE]) -> Self {
        let mut positions = [0; 26];
        for (index, &letter) in letters.iter().enumerate() {
            positions[usize::from(letter - b'A')] = index;
        }
        Self { letters, positions }
    }

    pub(super) fn coordinates(&self, letter: u8) -> (usize, usize) {
        let index = self.positions[usize::from(letter - b'A')];
        (index / SIDE, index % SIDE)
    }

    pub(super) fn letter(&self, row: usize, column: usize) -> u8 {
        self.letters[row * SIDE + column]
    }
}

pub(super) fn plaintext_letters(text: &str) -> Result<Vec<u8>, CipherError> {
    text.chars()
        .filter(|character| !character.is_whitespace() && !character.is_ascii_punctuation())
        .map(|character| {
            square_letter(character).ok_or_else(|| {
                CipherError::InvalidInput(format!(
                    "character {character:?} is outside the 5×5 square"
                ))
            })
        })
        .collect()
}

fn square_letter(character: char) -> Option<u8> {
    match character.to_ascii_uppercase() {
        'J' => Some(b'I'),
        letter @ 'A'..='Z' => Some(letter as u8),
        _ => None,
    }
}
