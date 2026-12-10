//! Each package on Kidō's list is signed: an ed25519 signature, in hex, over the plugin's id, its
//! version and the package's SHA-256, by the key that only the publish step of this repository
//! holds. Kidō offers a listed plugin only with a signature of [`KIDOU`].

use std::fmt::Write as _;

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};

/// The public half of the key that signs Kidō's list.
pub const KIDOU: [u8; 32] = [
    0x2f, 0x9b, 0x4b, 0xd3, 0x78, 0xd1, 0x0e, 0xf8, 0xc4, 0xa7, 0x85, 0x8c, 0xe7, 0x9a, 0x6b, 0x79,
    0xb8, 0xf8, 0x13, 0xaa, 0x37, 0xb8, 0x90, 0xe6, 0x85, 0x1e, 0x3c, 0xa7, 0xa6, 0x6e, 0xbb, 0x41,
];

/// The bytes the signature of the plugin `id` at `version`, of the package of SHA-256 `sha256`
/// (hex, lowercase), signs.
pub fn message(id: &str, version: &str, sha256: &str) -> Vec<u8> {
    format!("kidou-plugin 1\n{id}\n{version}\n{sha256}").into_bytes()
}

/// Whether `signature` is the signature of `key` over [`message`] of the other three.
pub fn verify(key: &[u8; 32], id: &str, version: &str, sha256: &str, signature: &str) -> bool {
    let (Ok(key), Some(signature)) = (VerifyingKey::from_bytes(key), bytes::<64>(signature)) else {
        return false;
    };
    let signature = Signature::from_bytes(&signature);
    key.verify_strict(&message(id, version, sha256), &signature)
        .is_ok()
}

/// The signature, in hex, of the secret key `secret` over [`message`] of the other three. The
/// publish step signs with OpenSSL, which gives the same bytes.
pub fn sign(secret: &[u8; 32], id: &str, version: &str, sha256: &str) -> String {
    let signature = SigningKey::from_bytes(secret).sign(&message(id, version, sha256));
    hex(&signature.to_bytes())
}

/// The public half of the secret key `secret`.
pub fn public(secret: &[u8; 32]) -> [u8; 32] {
    SigningKey::from_bytes(secret).verifying_key().to_bytes()
}

/// `bytes` in lowercase hex.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    })
}

/// The `N` bytes of the hex text `text`, if it is that.
fn bytes<const N: usize>(text: &str) -> Option<[u8; N]> {
    let digits = text.as_bytes();
    if digits.len() != N * 2 || !digits.iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    let mut out = [0; N];
    for (byte, pair) in out.iter_mut().zip(digits.as_chunks::<2>().0) {
        let pair = std::str::from_utf8(pair).ok()?;
        *byte = u8::from_str_radix(pair, 16).ok()?;
    }
    Some(out)
}
