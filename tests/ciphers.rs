use dramax::ciphers::{Alphabet, Atbash, Caesar, Cipher, CipherError, Rot13};

#[test]
fn caesar_preserves_case_and_leaves_other_characters_in_place() {
    let cipher = Caesar::new(3);
    assert_eq!(cipher.encrypt("Az, café 🙂!").unwrap(), "Dc, fdié 🙂!");
    assert_eq!(cipher.decrypt("Dc, fdié 🙂!").unwrap(), "Az, café 🙂!");
    assert_eq!(cipher.encrypt("").unwrap(), "");
    assert_eq!(cipher.decrypt("").unwrap(), "");
}

#[test]
fn caesar_wraps_signed_shifts() {
    for (shift, expected) in [
        (0, "A"),
        (-1, "Z"),
        (29, "D"),
        (i64::MIN, "S"),
        (i64::MAX, "H"),
    ] {
        let cipher = Caesar::new(shift);
        assert_eq!(cipher.encrypt("A").unwrap(), expected);
        assert_eq!(cipher.decrypt(expected).unwrap(), "A");
    }
}

#[test]
fn caesar_matches_custom_unicode_alphabet_exactly() {
    let alphabet = Alphabet::new("aA🙂").unwrap();
    let cipher = Caesar::with_alphabet(1, alphabet);
    assert_eq!(cipher.encrypt("aA-🙂ä").unwrap(), "A🙂-aä");
    assert_eq!(cipher.decrypt("A🙂-aä").unwrap(), "aA-🙂ä");
}

#[test]
fn rot13_matches_known_text_in_both_directions() {
    assert_eq!(
        Rot13.encrypt("Hello, World! 123 🐋").unwrap(),
        "Uryyb, Jbeyq! 123 🐋"
    );
    assert_eq!(
        Rot13.decrypt("Uryyb, Jbeyq! 123 🐋").unwrap(),
        "Hello, World! 123 🐋"
    );
}

#[test]
fn custom_alphabet_rejects_empty_and_repeated_characters() {
    assert_eq!(Alphabet::new("").unwrap_err(), CipherError::EmptyAlphabet);
    assert_eq!(
        Alphabet::new("α🙂α").unwrap_err(),
        CipherError::DuplicateAlphabetCharacter('α')
    );
}

#[test]
fn atbash_matches_known_text_in_both_directions() {
    assert_eq!(
        Atbash.encrypt("Hello, World! 123 🐋").unwrap(),
        "Svool, Dliow! 123 🐋"
    );
    assert_eq!(
        Atbash.decrypt("Svool, Dliow! 123 🐋").unwrap(),
        "Hello, World! 123 🐋"
    );
}

#[test]
fn caller_defined_cipher_uses_the_same_interface() {
    struct Identity;

    impl Cipher for Identity {
        fn encrypt(&self, plaintext: &str) -> Result<String, CipherError> {
            Ok(plaintext.to_owned())
        }

        fn decrypt(&self, ciphertext: &str) -> Result<String, CipherError> {
            Ok(ciphertext.to_owned())
        }
    }

    let caesar = Caesar::new(1);
    let ciphers: [(&dyn Cipher, &str); 2] = [(&Identity, "A!"), (&caesar, "B!")];
    for (cipher, expected) in ciphers {
        assert_eq!(cipher.encrypt("A!").unwrap(), expected);
        assert_eq!(cipher.decrypt(expected).unwrap(), "A!");
    }
}
