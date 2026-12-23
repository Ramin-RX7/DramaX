use std::fs;
use std::io::ErrorKind;

use dramax::hash::{
    DigestExportFormat, HashAlgorithm, VerifyFileError, export_text_digests, hash_bytes, hash_file,
    hash_text, verify_file,
};

#[test]
fn hashes_known_message_with_every_algorithm() {
    use HashAlgorithm::*;

    // Independently checked against Python hashlib.
    let vectors = [
        (Md5, "900150983cd24fb0d6963f7d28e17f72"),
        (Sha1, "a9993e364706816aba3e25717850c26c9cd0d89d"),
        (
            Sha224,
            "23097d223405d8228642a477bda255b32aadbce4bda0b3f7e36c9da7",
        ),
        (
            Sha256,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        ),
        (
            Sha384,
            "cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7",
        ),
        (
            Sha512,
            "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f",
        ),
        (
            Sha3_224,
            "e642824c3f8cf24ad09234ee7d3c766fc9a3a5168d0c94ad73b46fdf",
        ),
        (
            Sha3_256,
            "3a985da74fe225b2045c172d6bd390bd855f086e3e9d525b46bfe24511431532",
        ),
        (
            Sha3_384,
            "ec01498288516fc926459f58e2c6ad8df9b473cb0fc08c2596da7cf0e49be4b298d88cea927ac7f539f1edf228376d25",
        ),
        (
            Sha3_512,
            "b751850b1a57168a5693cd924b6b096e08f621827444f70d884f5d0240d2712e10e116e9192af3c91a7ec57647e3934057340b4cf408d5a56592f8274eec53f0",
        ),
    ];

    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("known-message");
    fs::write(&path, b"abc").unwrap();

    for (algorithm, expected) in vectors {
        assert_eq!(hash_text(algorithm, "abc"), expected, "{algorithm:?}");
        assert_eq!(
            hash_file(algorithm, &path).unwrap(),
            expected,
            "{algorithm:?}"
        );
        assert!(
            verify_file(algorithm, &path, expected).unwrap(),
            "{algorithm:?}"
        );
    }
}

#[test]
fn hashes_exact_text_and_raw_bytes() {
    use HashAlgorithm::Sha256;

    assert_eq!(
        hash_text(Sha256, "café\r\n"),
        "7f2adbdb77890209f13a322e75d8aa13b9169722e702a2e367250125d33e8832"
    );
    assert_eq!(
        hash_bytes(Sha256, &[0, 255, 128, 10]),
        "6d6f7836f1e146dc0204afb5133dae52fdc05603d8ac2dc793b481b0e0829fd1"
    );
    assert_eq!(
        hash_bytes(Sha256, b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
}

#[test]
fn hashes_empty_file_and_binary_file_spanning_many_reads() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("bytes.bin");
    let bytes: Vec<_> = (0..=u8::MAX).cycle().take(262_400).collect();
    fs::write(&path, bytes).unwrap();

    assert_eq!(
        hash_file(HashAlgorithm::Sha256, &path).unwrap(),
        "85e1298a87a2077b5de87c6ea60e77be9ceba06f955c51b73676ee5a71f1187f"
    );

    fs::write(&path, []).unwrap();
    assert_eq!(
        hash_file(HashAlgorithm::Sha256, &path).unwrap(),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
}

#[test]
fn file_hash_returns_missing_file_error() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("missing");

    let error = hash_file(HashAlgorithm::Sha256, path).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::NotFound);
}

#[test]
fn exports_labeled_text_in_requested_order() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("digests.txt");
    let algorithms = [HashAlgorithm::Sha3_256, HashAlgorithm::Md5];

    export_text_digests("abc", &algorithms, &path, DigestExportFormat::Text).unwrap();

    assert_eq!(
        fs::read_to_string(path).unwrap(),
        concat!(
            "sha3-256: 3a985da74fe225b2045c172d6bd390bd855f086e3e9d525b46bfe24511431532\n",
            "md5: 900150983cd24fb0d6963f7d28e17f72\n",
        )
    );
}

#[test]
fn exports_named_json_digests() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("digests.json");
    let algorithms = [HashAlgorithm::Sha256, HashAlgorithm::Sha3_256];

    export_text_digests("abc", &algorithms, &path, DigestExportFormat::Json).unwrap();

    let actual: serde_json::Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    assert_eq!(
        actual,
        serde_json::json!({
            "sha256": "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            "sha3-256": "3a985da74fe225b2045c172d6bd390bd855f086e3e9d525b46bfe24511431532",
        })
    );
}

#[test]
fn rejects_empty_and_duplicate_selections_without_creating_a_file() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("digests.json");
    let duplicate_algorithms = [HashAlgorithm::Sha256, HashAlgorithm::Sha256];

    for algorithms in [&[][..], &duplicate_algorithms[..]] {
        let error =
            export_text_digests("abc", algorithms, &path, DigestExportFormat::Json).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::InvalidInput);
    }
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
}

#[test]
fn leaves_existing_export_untouched() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("existing.txt");
    fs::write(&path, "original contents").unwrap();

    let error = export_text_digests(
        "abc",
        &[HashAlgorithm::Sha256],
        &path,
        DigestExportFormat::Text,
    )
    .unwrap_err();

    assert_eq!(error.kind(), ErrorKind::AlreadyExists);
    assert_eq!(fs::read_to_string(path).unwrap(), "original contents");
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
}

#[test]
fn verifies_uppercase_digest_and_reports_mismatch() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("bytes.bin");
    fs::write(&path, [0, 255, 128, 10]).unwrap();

    let expected = "6D6F7836F1E146DC0204AFB5133DAE52FDc05603d8ac2dc793b481b0e0829fd1";
    assert!(verify_file(HashAlgorithm::Sha256, &path, expected).unwrap());

    fs::write(&path, [0, 255, 128, 11]).unwrap();
    assert!(!verify_file(HashAlgorithm::Sha256, &path, expected).unwrap());
}

#[test]
fn distinguishes_malformed_digests_from_file_errors() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("missing");
    let valid = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

    for malformed in ["abc".to_owned(), "GG".repeat(32), format!(" {valid}")] {
        assert!(matches!(
            verify_file(HashAlgorithm::Sha256, &path, &malformed),
            Err(VerifyFileError::MalformedDigest)
        ));
    }
    assert!(matches!(
        verify_file(HashAlgorithm::Sha256, path, valid),
        Err(VerifyFileError::Io(error)) if error.kind() == ErrorKind::NotFound
    ));
}
