//! Every room has its own key, which is stored encrypted with the master key. A sealed text is base64
//! of a 12 byte nonce and then the AES-256-GCM output.

use aes_gcm::{
    Aes256Gcm,
    aead::{Aead, KeyInit},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use rand::RngExt;

use crate::core::error::{Result, internal};

pub fn seal(key: &[u8; 32], plain: &[u8]) -> Result<String> {
    let nonce: [u8; 12] = rand::rng().random();
    let sealed = Aes256Gcm::new(&(*key).into())
        .encrypt(&nonce.into(), plain)
        .map_err(|_| internal("a text could not be encrypted"))?;
    Ok(STANDARD.encode([&nonce[..], &sealed].concat()))
}

pub fn open(key: &[u8; 32], sealed: &str) -> Result<Vec<u8>> {
    let broken = || internal("a text could not be decrypted: is CHAT_MASTER_KEY the same as before?");
    let bytes = STANDARD.decode(sealed).map_err(|_| broken())?;
    let (nonce, rest) = bytes.split_first_chunk::<12>().ok_or_else(broken)?;
    Aes256Gcm::new(&(*key).into()).decrypt(&(*nonce).into(), rest).map_err(|_| broken())
}

/// A new key, and the form in which it is stored.
pub fn new_key(master: &[u8; 32]) -> Result<([u8; 32], String)> {
    let key: [u8; 32] = rand::rng().random();
    Ok((key, seal(master, &key)?))
}

pub fn room_key(master: &[u8; 32], stored: &str) -> Result<[u8; 32]> {
    open(master, stored)?.try_into().map_err(|_| internal("a room key has the wrong length"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_right_key_opens_a_text() {
        let master = [7; 32];
        let (key, stored) = new_key(&master).unwrap();
        assert_eq!(room_key(&master, &stored).unwrap(), key);
        let sealed = seal(&key, b"hello").unwrap();
        assert_eq!(open(&key, &sealed).unwrap(), b"hello");
        assert_ne!(seal(&key, b"hello").unwrap(), sealed, "a nonce is used once");
        assert!(open(&master, &sealed).is_err());
        assert!(open(&key, "short").is_err());
    }
}
