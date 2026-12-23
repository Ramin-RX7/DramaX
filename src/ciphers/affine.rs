use super::{ASCII_ALPHABET_LEN, Alphabet, Cipher, CipherError, transform};

/// Applies an invertible linear shift to alphabet positions.
/// The default preserves ASCII letter case, and characters outside the alphabet pass through.
#[derive(Clone, Debug)]
pub struct Affine {
    multiplier: i64,
    shift: i64,
    inverse: i64,
    modulus: i64,
    alphabet: Option<Alphabet>,
}

impl Affine {
    /// Creates an Affine cipher over ASCII letters.
    ///
    /// # Errors
    ///
    /// Returns an error if the multiplier is not coprime to 26.
    pub fn new(multiplier: i64, shift: i64) -> Result<Self, CipherError> {
        Self::configured(multiplier, shift, None)
    }

    /// Creates an Affine cipher over an exact-match custom alphabet.
    ///
    /// # Errors
    ///
    /// Returns an error if the multiplier is not coprime to the alphabet length.
    pub fn with_alphabet(
        multiplier: i64,
        shift: i64,
        alphabet: Alphabet,
    ) -> Result<Self, CipherError> {
        Self::configured(multiplier, shift, Some(alphabet))
    }

    fn configured(
        multiplier: i64,
        shift: i64,
        alphabet: Option<Alphabet>,
    ) -> Result<Self, CipherError> {
        // Unique Unicode scalar values bound the modulus and its products well within i64.
        let modulus = alphabet.as_ref().map_or(ASCII_ALPHABET_LEN, Alphabet::len) as i64;
        let multiplier = multiplier.rem_euclid(modulus);
        let inverse = modular_inverse(multiplier, modulus).ok_or_else(|| {
            CipherError::InvalidKey(
                "affine multiplier must be coprime to the alphabet length".into(),
            )
        })?;
        Ok(Self {
            multiplier,
            shift: shift.rem_euclid(modulus),
            inverse,
            modulus,
            alphabet,
        })
    }
}

impl Cipher for Affine {
    fn encrypt(&self, plaintext: &str) -> Result<String, CipherError> {
        Ok(transform(plaintext, self.alphabet.as_ref(), |position| {
            (self.multiplier * position as i64 + self.shift).rem_euclid(self.modulus) as usize
        }))
    }

    fn decrypt(&self, ciphertext: &str) -> Result<String, CipherError> {
        Ok(transform(ciphertext, self.alphabet.as_ref(), |position| {
            (self.inverse * (position as i64 - self.shift)).rem_euclid(self.modulus) as usize
        }))
    }
}

fn modular_inverse(value: i64, modulus: i64) -> Option<i64> {
    let (mut remainder, mut next_remainder) = (modulus, value);
    let (mut coefficient, mut next_coefficient) = (0, 1);
    while next_remainder != 0 {
        let quotient = remainder / next_remainder;
        (remainder, next_remainder) = (next_remainder, remainder % next_remainder);
        (coefficient, next_coefficient) =
            (next_coefficient, coefficient - quotient * next_coefficient);
    }
    (remainder == 1).then(|| coefficient.rem_euclid(modulus))
}
