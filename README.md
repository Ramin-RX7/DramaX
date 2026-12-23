# DramaX

DramaX is a planned Rust library and command-line tool for working with classical ciphers and computing and verifying message and file digests. It redesigns the original Python project around a reusable library API, with a CLI that calls the same public operations. The Python version is available in Git history as a reference for feature coverage and behavior.

## Requirements

- Provide a Rust library that callers can use without depending on the CLI or terminal output.
- Support encryption and decryption for selected classical ciphers. Document each cipher's key format, alphabet, case handling, and treatment of characters outside the alphabet. Classical ciphers are intended for education and interoperability.
- Compute and verify digests for messages and files using maintained implementations. Require an explicit algorithm for verification and document any legacy algorithms as compatibility features.
- Stream file inputs with bounded memory. Define how byte input and text encodings are handled.
- Provide a CLI for the supported library operations, with clear input errors and meaningful exit codes.
- Verify behavior with automated tests grounded in documented requirements, independently sourced expected outputs, and CLI integration checks.
- Measure performance on representative inputs using release builds. Measure computation and file I/O separately when comparing implementations.

## Status

The Rust library computes text, byte, and file digests with MD5, SHA-1, SHA-2, and SHA-3. MD5 and SHA-1 are provided for legacy checksums. File inputs are streamed with bounded memory. Verify a file using an explicit algorithm and a hexadecimal digest. Verification distinguishes a checksum mismatch from malformed input and file I/O errors.

The library provides Caesar, ROT13, Atbash, and Vigenère through the `Cipher` trait. The default ASCII alphabet preserves letter case and leaves other characters unchanged. Caesar and Vigenère also accept ordered custom Unicode alphabets that match characters exactly. Vigenère advances its key only when it transforms a character.

```rust
use dramax::ciphers::{Cipher, Vigenere};

let cipher = Vigenere::new("LEMON").unwrap();
assert_eq!(cipher.encrypt("Attack at dawn!").unwrap(), "Lxfopv ef rnhr!");
```

The cipher library also includes Affine, Simple Substitution, Keyword, Beaufort, Autokey, Gronsfeld, Rail Fence, Columnar Transposition, Polybius, Playfair.

Rail Fence and Columnar Transposition reorder all Unicode characters, including whitespace. Polybius and Playfair use a 5×5 square and return canonical uppercase plaintext. Playfair preserves filler letters when decrypting.

Export digests of one text input to a new file as labeled plain text or JSON. Plain text follows the order of the selected algorithms. JSON uses algorithm names as object keys.

Development is focused on the library. CLI feature development begins after the library phase. Use stable Rust to build and test the project.

```sh
cargo run -- --help
cargo test
```

See [AGENTS.md](AGENTS.md) for feature definitions and contributor commands.
