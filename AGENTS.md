# DramaX contributor guide

## Project history and direction

DramaX began as a Python terminal application with classical cipher implementations, digest utilities, dictionary generation, and password and hash recovery tools. The Python source remains available in Git history. Use it as a reference for existing behavior and format compatibility where relevant.

Build the Rust edition around a reusable library and a thin CLI. Select useful behavior from the original project and define it explicitly before implementing it. Design the Rust modules and public API around those requirements. Keep terminal interaction, argument parsing, and exit-code handling at the CLI boundary. Keep the original `LICENSE` in the repository.

## Feature definitions

| Feature | Required behavior | Status |
| --- | --- | --- |
| Classical ciphers | Encrypt and decrypt through the public `Cipher` trait. Document each cipher's key, alphabet, and text handling. | Caesar and Vigenère support ASCII and custom alphabets. ROT13 and Atbash are available. Also available: Affine, Simple Substitution, Keyword, Beaufort, Autokey, Gronsfeld, Rail Fence, Columnar Transposition, Polybius, Playfair. |
| Message digests | Compute a digest from bytes using an explicitly selected algorithm. Hash text as UTF-8. | Available for MD5, SHA-1, SHA-2, and SHA-3. |
| Text digest export | Write digests of one UTF-8 text input as labeled plain text or JSON. Require distinct algorithms and create a new destination file. | Available. |
| File digests and verification | Compute file digests with bounded memory and verify them against an expected digest. Report a malformed digest, a mismatch, and an I/O failure distinctly. | Available. |
| Command-line interface | Expose supported library operations with help text, readable errors, and documented exit codes. | Help and version flags available. Usage errors exit with code 2. Library commands are planned. |

The Cargo package has a library target in `src/lib.rs`, a CLI in `src/main.rs`, and integration tests in `tests/`. Develop and test the library features first. Begin CLI feature development after the library phase.

## Code and documentation

- Prefer clear abstractions that separate responsibilities or capture genuinely shared behavior. Keep the implementation and control flow simple. Introduce traits or additional layers when they make callers easier to understand or support a concrete extension point.
- Use descriptive names, explicit input types, and errors that callers can act on. Keep public behavior consistent across the library and CLI.
- Use maintained libraries for modern cryptographic primitives. Document legacy algorithms and classical ciphers where they are exposed.
- Write concise Rustdoc for public APIs. Record input constraints, output semantics, and failure cases. Add brief inline comments where the reason for a decision would be hard to infer from the code.
- Measure representative workloads in release builds before optimizing. Record enough about inputs and build settings to reproduce performance comparisons.

## Tests

- Derive tests from feature requirements and observable behavior. Keep expected outputs independent of the implementation. Use published vectors, independently established fixtures, or small hand-checked examples for known-answer tests.
- Require the production code to satisfy the behavior the tests specify. When a test fails, resolve any discrepancy against the requirement. Change the expectation only when the requirement changes or the fixture is demonstrably wrong.
- Cover valid inputs, boundary cases, and documented error paths. Use round-trip tests as additional coverage alongside known-answer tests, since matching encryption and decryption errors can still pass a round trip.
- Exercise public library entry points and add CLI integration tests for arguments, output, and exit status as commands become available.

## Run and test commands

Run these commands from the repository root. `rust-toolchain.toml` selects stable Rust with Rustfmt and Clippy.

On `x86_64-pc-windows-gnu`, put the MinGW-w64 Binutils directory containing `dlltool.exe` and `as.exe` on `PATH` before building or testing.

| Task | Command | Status |
| --- | --- | --- |
| Run the CLI | `cargo run -- --help` | Available |
| Run tests | `cargo test` | Available |
| Check formatting | `cargo fmt --check` | Available |
| Run Clippy | `cargo clippy --all-targets` | Available |

## Keep this guide current

Update this file in the same change that adds, removes, or modifies a feature, changes a public behavior, or changes how contributors build, run, or test the project. Verify command examples against the current checkout when changing them. Update the README when user-facing requirements or project status change.
