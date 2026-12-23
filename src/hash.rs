//! Message and file checksums. MD5 and SHA-1 are for legacy compatibility.

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use digest::DynDigest;
use md5::Md5;
use sha1::Sha1;
use sha2::{Sha224, Sha256, Sha384, Sha512};
use sha3::{Sha3_224, Sha3_256, Sha3_384, Sha3_512};

/// Algorithm to use for a checksum.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HashAlgorithm {
    /// MD5, for legacy checksums.
    Md5,
    /// SHA-1, for legacy checksums.
    Sha1,
    Sha224,
    Sha256,
    Sha384,
    Sha512,
    Sha3_224,
    Sha3_256,
    Sha3_384,
    Sha3_512,
}

impl HashAlgorithm {
    fn new_hasher(self) -> Box<dyn DynDigest> {
        match self {
            Self::Md5 => Box::new(Md5::default()),
            Self::Sha1 => Box::new(Sha1::default()),
            Self::Sha224 => Box::new(Sha224::default()),
            Self::Sha256 => Box::new(Sha256::default()),
            Self::Sha384 => Box::new(Sha384::default()),
            Self::Sha512 => Box::new(Sha512::default()),
            Self::Sha3_224 => Box::new(Sha3_224::default()),
            Self::Sha3_256 => Box::new(Sha3_256::default()),
            Self::Sha3_384 => Box::new(Sha3_384::default()),
            Self::Sha3_512 => Box::new(Sha3_512::default()),
        }
    }
}

/// Computes a lowercase hexadecimal digest of the supplied bytes.
pub fn hash_bytes(algorithm: HashAlgorithm, bytes: &[u8]) -> String {
    let mut hasher = algorithm.new_hasher();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

/// Computes a lowercase hexadecimal digest of the text's exact UTF-8 bytes.
pub fn hash_text(algorithm: HashAlgorithm, text: &str) -> String {
    hash_bytes(algorithm, text.as_bytes())
}

/// Streams a file's raw bytes and returns a lowercase hexadecimal digest.
///
/// # Errors
///
/// Returns the I/O error if the file cannot be opened or read.
pub fn hash_file(algorithm: HashAlgorithm, path: impl AsRef<Path>) -> io::Result<String> {
    let mut hasher = algorithm.new_hasher();
    update_from_file(path.as_ref(), hasher.as_mut())?;
    Ok(hex::encode(hasher.finalize()))
}

fn update_from_file(path: &Path, hasher: &mut dyn DynDigest) -> io::Result<()> {
    let mut file = File::open(path)?;
    let mut buffer = [0; 32 * 1024];

    loop {
        match file.read(&mut buffer) {
            Ok(0) => return Ok(()),
            Ok(length) => hasher.update(&buffer[..length]),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        }
    }
}
