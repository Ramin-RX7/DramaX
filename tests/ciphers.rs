use dramax::ciphers::{Alphabet, Atbash, Caesar, Cipher, CipherError, Rot13, Vigenere};

#[test]
fn playfair_matches_the_standard_known_answer() {
    use dramax::ciphers::Playfair;

    let cipher = Playfair::new("PLAYFAIREXAMPLE").unwrap();
    assert_eq!(
        cipher.encrypt("Hide the gold in the tree stump!").unwrap(),
        "BMODZBXDNABEKUDMUIXMMOUVIF"
    );
    assert_eq!(
        cipher
            .decrypt("BM OD ZB XD NA BE KU DM UI XM MO UV IF")
            .unwrap(),
        "HIDETHEGOLDINTHETREXESTUMP"
    );
}

#[test]
fn playfair_normalizes_plaintext_and_preserves_fillers() {
    use dramax::ciphers::Playfair;

    let cipher = Playfair::new("LOGARITHM").unwrap();
    let ciphertext = cipher.encrypt("Jig, XX!").unwrap();
    assert_eq!(cipher.decrypt(&ciphertext).unwrap(), "IXIGXQXQ");
    assert_eq!(cipher.encrypt("").unwrap(), "");
    assert_eq!(cipher.decrypt("").unwrap(), "");
    assert!(matches!(
        cipher.encrypt("Room 2"),
        Err(CipherError::InvalidInput(_))
    ));
}

#[test]
fn playfair_rejects_malformed_keys_and_ciphertext() {
    use dramax::ciphers::Playfair;

    assert!(matches!(Playfair::new(""), Err(CipherError::EmptyKey)));
    assert!(matches!(
        Playfair::new("12"),
        Err(CipherError::InvalidKeyCharacter('1'))
    ));
    let cipher = Playfair::new("LOGARITHM").unwrap();
    for invalid in ["A", "A B", "AJ", "A!", "AA"] {
        assert!(matches!(
            cipher.decrypt(invalid),
            Err(CipherError::InvalidInput(_))
        ));
    }
}

#[test]
fn polybius_matches_keyed_and_unkeyed_coordinate_vectors() {
    use dramax::ciphers::Polybius;

    let unkeyed = Polybius::new();
    assert_eq!(unkeyed.encrypt("Jig!").unwrap(), "242422");
    assert_eq!(unkeyed.decrypt("24 24\n22").unwrap(), "IIG");
    assert_eq!(unkeyed.decrypt("").unwrap(), "");

    // The National Museums Scotland example uses the opposite coordinate order.
    let keyed = Polybius::with_keyword("POLYBIUS").unwrap();
    assert_eq!(keyed.encrypt("Example").unwrap(), "32542442111332");
    assert_eq!(keyed.decrypt("32542442111332").unwrap(), "EXAMPLE");
}

#[test]
fn polybius_rejects_bad_coordinates_and_unsupported_plaintext() {
    use dramax::ciphers::Polybius;

    let cipher = Polybius::new();
    for invalid in ["15 3", "10", "66", "a1"] {
        assert!(matches!(
            cipher.decrypt(invalid),
            Err(CipherError::InvalidInput(_))
        ));
    }
    assert!(matches!(
        cipher.encrypt("Room 2"),
        Err(CipherError::InvalidInput(_))
    ));
    assert!(matches!(
        Polybius::with_keyword(""),
        Err(CipherError::EmptyKey)
    ));
}

#[test]
fn columnar_transposition_handles_uneven_rows_and_duplicate_key_letters() {
    use dramax::ciphers::ColumnarTransposition;

    let cipher = ColumnarTransposition::new("BaNaNa").unwrap();
    assert_eq!(cipher.encrypt("ATTACKATDAWN").unwrap(), "TTAAKNAATDCW");
    assert_eq!(cipher.decrypt("TTAAKNAATDCW").unwrap(), "ATTACKATDAWN");
    assert_eq!(cipher.encrypt("aβ🙂!Z").unwrap(), "β!a🙂Z");
    assert_eq!(cipher.decrypt("β!a🙂Z").unwrap(), "aβ🙂!Z");
    assert_eq!(cipher.encrypt("").unwrap(), "");
    assert!(matches!(
        ColumnarTransposition::new(""),
        Err(CipherError::EmptyKey)
    ));
}

#[test]
fn rail_fence_matches_a_three_rail_known_answer() {
    use dramax::ciphers::RailFence;

    let cipher = RailFence::new(3).unwrap();
    assert_eq!(
        cipher.encrypt("WEAREDISCOVEREDFLEEATONCE").unwrap(),
        "WECRLTEERDSOEEFEAOCAIVDEN"
    );
    assert_eq!(
        cipher.decrypt("WECRLTEERDSOEEFEAOCAIVDEN").unwrap(),
        "WEAREDISCOVEREDFLEEATONCE"
    );
    assert_eq!(cipher.encrypt("a β🙂Z").unwrap(), "aZ 🙂β");
    assert_eq!(cipher.decrypt("aZ 🙂β").unwrap(), "a β🙂Z");
    assert_eq!(cipher.encrypt("").unwrap(), "");
    assert_eq!(
        RailFence::new(usize::MAX).unwrap().decrypt("hi").unwrap(),
        "hi"
    );
    assert!(matches!(RailFence::new(1), Err(CipherError::InvalidKey(_))));
}

#[test]
fn gronsfeld_repeats_digits_and_preserves_leading_zero() {
    use dramax::ciphers::Gronsfeld;

    let cipher = Gronsfeld::new("012").unwrap();
    assert_eq!(cipher.encrypt("Ab-cZ!").unwrap(), "Ac-eZ!");
    assert_eq!(cipher.decrypt("Ac-eZ!").unwrap(), "Ab-cZ!");

    let cipher = Gronsfeld::with_alphabet("91", Alphabet::new("αβ🙂").unwrap()).unwrap();
    assert_eq!(cipher.encrypt("α-β🙂").unwrap(), "α-🙂🙂");
    assert_eq!(cipher.decrypt("α-🙂🙂").unwrap(), "α-β🙂");
    assert!(matches!(Gronsfeld::new(""), Err(CipherError::EmptyKey)));
    assert!(matches!(
        Gronsfeld::new("١"),
        Err(CipherError::InvalidKeyCharacter('١'))
    ));
}

#[test]
fn autokey_matches_plaintext_feedback_vector() {
    use dramax::ciphers::Autokey;

    let cipher = Autokey::new("QUEENLY").unwrap();
    assert_eq!(cipher.encrypt("ATTACK AT DAWN").unwrap(), "QNXEPV YT WTWP");
    assert_eq!(cipher.decrypt("QNXEPV YT WTWP").unwrap(), "ATTACK AT DAWN");

    let cipher = Autokey::with_alphabet("β", Alphabet::new("αβ🙂").unwrap()).unwrap();
    assert_eq!(cipher.encrypt("α-αβ🙂").unwrap(), "β-αβα");
    assert_eq!(cipher.decrypt("β-αβα").unwrap(), "α-αβ🙂");
    assert!(matches!(Autokey::new(""), Err(CipherError::EmptyKey)));
}

#[test]
fn beaufort_matches_the_aca_known_answer() {
    use dramax::ciphers::Beaufort;

    let cipher = Beaufort::new("RECIPROCAL").unwrap();
    assert_eq!(
        cipher.encrypt("C EQUALS K MINUS P").unwrap(),
        "P AMOPGW S ODEKK T"
    );
    assert_eq!(
        cipher.decrypt("P AMOPGW S ODEKK T").unwrap(),
        "C EQUALS K MINUS P"
    );
    let cipher = Beaufort::with_alphabet("β🙂", Alphabet::new("αβ🙂").unwrap()).unwrap();
    assert_eq!(cipher.encrypt("α-αβ").unwrap(), "β-🙂α");
    assert_eq!(cipher.decrypt("β-🙂α").unwrap(), "α-αβ");
}

#[test]
fn keyword_keeps_first_occurrences_and_appends_unused_letters() {
    use dramax::ciphers::Keyword;

    let cipher = Keyword::new("Balloon").unwrap();
    assert_eq!(cipher.encrypt("AbCdEfG!").unwrap(), "BaLoNcD!");
    assert_eq!(cipher.decrypt("BaLoNcD!").unwrap(), "AbCdEfG!");
    assert!(matches!(Keyword::new(""), Err(CipherError::EmptyKey)));

    let cipher = Keyword::with_alphabet("🙂🙂", Alphabet::new("αβ🙂").unwrap()).unwrap();
    assert_eq!(cipher.encrypt("α-β🙂").unwrap(), "🙂-αβ");
    assert_eq!(cipher.decrypt("🙂-αβ").unwrap(), "α-β🙂");
}

#[test]
fn simple_substitution_uses_forward_and_inverse_permutations() {
    use dramax::ciphers::SimpleSubstitution;

    let cipher = SimpleSubstitution::new("qwertyuiopasdfghjklzxcvbnm").unwrap();
    assert_eq!(cipher.encrypt("Abc xyz?").unwrap(), "Qwe bnm?");
    assert_eq!(cipher.decrypt("Qwe bnm?").unwrap(), "Abc xyz?");

    let cipher = SimpleSubstitution::with_alphabet("🙂αβ", Alphabet::new("αβ🙂").unwrap()).unwrap();
    assert_eq!(cipher.encrypt("α-β🙂").unwrap(), "🙂-αβ");
    assert_eq!(cipher.decrypt("🙂-αβ").unwrap(), "α-β🙂");
}

#[test]
fn simple_substitution_rejects_non_permutation_keys() {
    use dramax::ciphers::SimpleSubstitution;

    assert!(matches!(
        SimpleSubstitution::new("ABC"),
        Err(CipherError::InvalidKey(_))
    ));
    assert!(matches!(
        SimpleSubstitution::new("abcdefghijklmnopqrstuvwxya"),
        Err(CipherError::InvalidKey(_))
    ));
    assert!(matches!(
        SimpleSubstitution::new("abcdefghijklmnopqrstuvwxy?"),
        Err(CipherError::InvalidKeyCharacter('?'))
    ));
}

#[test]
fn affine_matches_known_answer_and_validates_inverse() {
    use dramax::ciphers::Affine;

    let cipher = Affine::new(5, 8).unwrap();
    assert_eq!(cipher.encrypt("Affine cipher!").unwrap(), "Ihhwvc swfrcp!");
    assert_eq!(cipher.decrypt("Ihhwvc swfrcp!").unwrap(), "Affine cipher!");
    assert_eq!(cipher.encrypt("").unwrap(), "");
    assert!(matches!(Affine::new(2, 0), Err(CipherError::InvalidKey(_))));
}

#[test]
fn affine_handles_signed_keys_and_custom_alphabets() {
    use dramax::ciphers::Affine;

    let cipher = Affine::with_alphabet(-1, -1, Alphabet::new("αβ🙂").unwrap()).unwrap();
    assert_eq!(cipher.encrypt("αβ-🙂!").unwrap(), "🙂β-α!");
    assert_eq!(cipher.decrypt("🙂β-α!").unwrap(), "αβ-🙂!");
}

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
fn vigenere_matches_the_lemon_vector_in_both_directions() {
    let cipher = Vigenere::new("LEMON").unwrap();
    assert_eq!(
        cipher.encrypt("Attack at dawn!").unwrap(),
        "Lxfopv ef rnhr!"
    );
    assert_eq!(
        cipher.decrypt("Lxfopv ef rnhr!").unwrap(),
        "Attack at dawn!"
    );
}

#[test]
fn vigenere_skips_nonletters_when_advancing_the_key() {
    let cipher = Vigenere::new("bC").unwrap();
    assert_eq!(cipher.encrypt("A-éa🙂 7A").unwrap(), "B-éc🙂 7B");
    assert_eq!(cipher.decrypt("B-éc🙂 7B").unwrap(), "A-éa🙂 7A");
    assert_eq!(cipher.encrypt("").unwrap(), "");
    assert_eq!(cipher.decrypt("").unwrap(), "");
}

#[test]
fn vigenere_uses_the_custom_alphabets_order_for_text_and_key() {
    let alphabet = Alphabet::new("αβ🙂").unwrap();
    let cipher = Vigenere::with_alphabet("β🙂", alphabet).unwrap();
    assert_eq!(cipher.encrypt("α-β🙂Α").unwrap(), "β-ααΑ");
    assert_eq!(cipher.decrypt("β-ααΑ").unwrap(), "α-β🙂Α");
}

#[test]
fn vigenere_validates_keys_against_the_selected_alphabet() {
    assert!(matches!(Vigenere::new(""), Err(CipherError::EmptyKey)));
    assert!(matches!(
        Vigenere::new("a7"),
        Err(CipherError::InvalidKeyCharacter('7'))
    ));

    let alphabet = Alphabet::new("aβ🙂").unwrap();
    assert!(matches!(
        Vigenere::with_alphabet("A", alphabet),
        Err(CipherError::InvalidKeyCharacter('A'))
    ));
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
