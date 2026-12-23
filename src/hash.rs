//! Message and file checksums. MD5 and SHA-1 are for legacy compatibility.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::fs::File;
use std::io::{self, Read, Write};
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
    /// Returns the canonical algorithm label used in exported digests.
    pub fn name(self) -> &'static str {
        match self {
            Self::Md5 => "md5",
            Self::Sha1 => "sha1",
            Self::Sha224 => "sha224",
            Self::Sha256 => "sha256",
            Self::Sha384 => "sha384",
            Self::Sha512 => "sha512",
            Self::Sha3_224 => "sha3-224",
            Self::Sha3_256 => "sha3-256",
            Self::Sha3_384 => "sha3-384",
            Self::Sha3_512 => "sha3-512",
        }
    }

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

/// A failure to verify a file against an expected digest.
#[derive(Debug)]
pub enum VerifyFileError {
    /// The expected digest has invalid hex or the wrong length for the algorithm.
    MalformedDigest,
    /// The file could not be opened or read.
    Io(io::Error),
}

impl fmt::Display for VerifyFileError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MalformedDigest => formatter
                .write_str("expected digest must be hexadecimal and match the algorithm's length"),
            Self::Io(error) => write!(formatter, "could not read file: {error}"),
        }
    }
}

impl Error for VerifyFileError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::MalformedDigest => None,
            Self::Io(error) => Some(error),
        }
    }
}

/// Compares a file's digest with an expected hexadecimal digest.
///
/// Accepts either hex case and returns `false` for a valid digest that differs
/// from the file's digest.
///
/// # Errors
///
/// Returns [`VerifyFileError::MalformedDigest`] for invalid hex or a length
/// that does not match the algorithm. Validation happens before reading the
/// file. File I/O failures return [`VerifyFileError::Io`].
pub fn verify_file(
    algorithm: HashAlgorithm,
    path: impl AsRef<Path>,
    expected_hex: &str,
) -> Result<bool, VerifyFileError> {
    let mut hasher = algorithm.new_hasher();
    if expected_hex.len() != hasher.output_size() * 2 {
        return Err(VerifyFileError::MalformedDigest);
    }
    let expected = hex::decode(expected_hex).map_err(|_| VerifyFileError::MalformedDigest)?;

    update_from_file(path.as_ref(), hasher.as_mut()).map_err(VerifyFileError::Io)?;
    Ok(hasher.finalize().as_ref() == expected.as_slice())
}

/// File format for exporting one text input's digests.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DigestExportFormat {
    /// One `algorithm: digest` line per algorithm, in the supplied order.
    Text,
    /// A JSON object mapping algorithm names to lowercase hexadecimal digests.
    Json,
}

/// Exports digests of the text's exact UTF-8 bytes to a new file.
///
/// # Errors
///
/// An empty list or a repeated algorithm returns [`io::ErrorKind::InvalidInput`].
/// An existing destination returns [`io::ErrorKind::AlreadyExists`]. Other
/// filesystem errors are returned to the caller.
pub fn export_text_digests(
    text: &str,
    algorithms: &[HashAlgorithm],
    destination: impl AsRef<Path>,
    format: DigestExportFormat,
) -> io::Result<()> {
    if algorithms.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "select at least one digest algorithm",
        ));
    }
    for (index, algorithm) in algorithms.iter().enumerate() {
        if algorithms[..index].contains(algorithm) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("duplicate digest algorithm: {}", algorithm.name()),
            ));
        }
    }

    let destination = destination.as_ref();
    let parent = destination
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
    let digests = algorithms
        .iter()
        .map(|&algorithm| (algorithm.name(), hash_text(algorithm, text)));

    match format {
        DigestExportFormat::Text => {
            for (name, digest) in digests {
                writeln!(temporary, "{name}: {digest}")?;
            }
        }
        DigestExportFormat::Json => {
            let object: BTreeMap<_, _> = digests.collect();
            serde_json::to_writer(&mut temporary, &object)?;
            writeln!(temporary)?;
        }
    }

    temporary.as_file().sync_all()?;
    temporary
        .persist_noclobber(destination)
        .map_err(|error| error.error)?;
    Ok(())
}
