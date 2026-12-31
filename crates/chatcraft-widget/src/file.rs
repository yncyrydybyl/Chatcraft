//! Encrypted attachments as the Matrix specification describes them (`v2`):
//! AES-256 in counter mode, with a SHA-256 of the encrypted data.

use aes::cipher::{KeyIvInit, StreamCipher};
use base64::{
    Engine,
    engine::general_purpose::{STANDARD_NO_PAD, URL_SAFE_NO_PAD},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

type Aes = ctr::Ctr64BE<aes::Aes256>;

/// Encrypts in place. Returns the `file` object, still without its `url`.
pub fn encrypt(data: &mut [u8]) -> Result<Value, String> {
    let (mut key, mut iv) = ([0u8; 32], [0u8; 16]);
    let random = web_sys::window().and_then(|w| w.crypto().ok()).ok_or("no source of random numbers")?;
    random.get_random_values_with_u8_array(&mut key).map_err(|_| "no random numbers")?;
    // The second half counts blocks and starts at zero.
    random.get_random_values_with_u8_array(&mut iv[..8]).map_err(|_| "no random numbers")?;
    Aes::new(&key.into(), &iv.into()).apply_keystream(data);
    Ok(json!({
        "v": "v2",
        "key": { "alg": "A256CTR", "ext": true, "k": URL_SAFE_NO_PAD.encode(key), "key_ops": ["encrypt", "decrypt"], "kty": "oct" },
        "iv": STANDARD_NO_PAD.encode(iv),
        "hashes": { "sha256": STANDARD_NO_PAD.encode(Sha256::digest(&*data)) },
    }))
}

/// Checks and decrypts in place.
pub fn decrypt(file: &Value, data: &mut [u8]) -> Result<(), String> {
    let text = |v: &Value| v.as_str().unwrap_or_default().trim_end_matches('=').to_owned();
    if file["v"] != "v2" || text(&file["hashes"]["sha256"]) != STANDARD_NO_PAD.encode(Sha256::digest(&*data)) {
        return Err("a file was changed or damaged".into());
    }
    let key: [u8; 32] = URL_SAFE_NO_PAD.decode(text(&file["key"]["k"])).ok().and_then(|k| k.try_into().ok()).ok_or("bad file key")?;
    let iv: [u8; 16] = STANDARD_NO_PAD.decode(text(&file["iv"])).ok().and_then(|k| k.try_into().ok()).ok_or("bad file key")?;
    Aes::new(&key.into(), &iv.into()).apply_keystream(data);
    Ok(())
}
