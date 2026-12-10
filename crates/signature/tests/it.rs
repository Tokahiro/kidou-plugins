//! A listed package's signature: OpenSSL's and this crate's agree, and a change to any part of
//! the entry, or another key, fails the check.

use ed25519_dalek::VerifyingKey;
use kidou_signature::{KIDOU, public, sign, verify};

const SECRET: [u8; 32] = [7; 32];
const ID: &str = "moonlight";
const VERSION: &str = "1.1.3";
const SUM: &str = "6d737077b849a830b16fb99736727ba448f8cfe0f8262bba2257f9fbf2662409";
/// `openssl pkeyutl -sign -rawin` over the message of the entry above, with the key of `SECRET`.
const OPENSSL: &str = "f637219d4c3d9aa49b01ccca59622ce189aada1768a435bcbecb1327b69b3d76\
                       659eef14a3d1cb3b209dcff6168bc66b58f488a9f1747458e7807017c3a88101";

#[test]
fn openssl_signs_as_this_crate_does() {
    assert_eq!(sign(&SECRET, ID, VERSION, SUM), OPENSSL);
    assert!(verify(&public(&SECRET), ID, VERSION, SUM, OPENSSL));
}

#[test]
fn a_changed_entry_or_another_key_fails() {
    let key = public(&SECRET);
    let other = public(&[8; 32]);
    let changed_sum = SUM.replace('6', "7");
    let flipped = format!("0{}", &OPENSSL[1..]);
    let no_hex = OPENSSL.replace('f', "g");
    let signed = format!("+{}", &OPENSSL[1..]);
    let cases = [
        ("another id", &key, ["dreamscape", VERSION, SUM, OPENSSL]),
        ("another version", &key, [ID, "1.1.4", SUM, OPENSSL]),
        (
            "another package",
            &key,
            [ID, VERSION, &changed_sum, OPENSSL],
        ),
        ("a changed signature", &key, [ID, VERSION, SUM, &flipped]),
        ("another key", &other, [ID, VERSION, SUM, OPENSSL]),
        ("a short signature", &key, [ID, VERSION, SUM, &OPENSSL[2..]]),
        ("no hex", &key, [ID, VERSION, SUM, &no_hex]),
        ("a sign in the hex", &key, [ID, VERSION, SUM, &signed]),
    ];
    for (case, key, [id, version, sum, signature]) in cases {
        assert!(!verify(key, id, version, sum, signature), "{case} passes");
    }
}

#[test]
fn kidou_trusts_a_strong_key() {
    let key = VerifyingKey::from_bytes(&KIDOU).expect("a point on the curve");
    assert!(!key.is_weak(), "KIDOU is a weak key");
}
