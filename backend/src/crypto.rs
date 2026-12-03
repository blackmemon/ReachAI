//! Encryption of provider keys and tokens (AES-256-GCM) and random tokens.

use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use rand::RngCore;
use sha2::{Digest, Sha256};

use crate::error::{AppError, Res};

pub struct Crypto {
    cipher: Aes256Gcm,
}

impl Crypto {
    pub fn new(key_hex: &str) -> Res<Crypto> {
        let key =
            hex::decode(key_hex).map_err(|_| AppError::Internal("master key is not hex".into()))?;
        let cipher = Aes256Gcm::new_from_slice(&key)
            .map_err(|_| AppError::Internal("master key must be 32 bytes".into()))?;
        Ok(Crypto { cipher })
    }
    /// Output: 12-byte nonce followed by the cipher text. `aad` ties the secret to its owner (tenant + integration).
    pub fn seal(&self, plain: &[u8], aad: &[u8]) -> Res<Vec<u8>> {
        let mut nonce = [0u8; 12];
        rand::thread_rng().fill_bytes(&mut nonce);
        let ct = self
            .cipher
            .encrypt(
                Nonce::from_slice(&nonce),
                aes_gcm::aead::Payload { msg: plain, aad },
            )
            .map_err(|_| AppError::Internal("encryption failed".into()))?;
        let mut out = nonce.to_vec();
        out.extend(ct);
        Ok(out)
    }
    pub fn open(&self, data: &[u8], aad: &[u8]) -> Res<Vec<u8>> {
        if data.len() < 13 {
            return Err(AppError::Internal("stored secret is damaged".into()));
        }
        self.cipher
            .decrypt(
                Nonce::from_slice(&data[..12]),
                aes_gcm::aead::Payload {
                    msg: &data[12..],
                    aad,
                },
            )
            .map_err(|_| AppError::Internal("stored secret could not be decrypted".into()))
    }
}

pub fn random_token() -> String {
    let mut b = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut b);
    hex::encode(b)
}

pub fn sha256_hex(s: &str) -> String {
    hex::encode(Sha256::digest(s.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seal_open_roundtrip_and_binding() {
        let c = Crypto::new(&"ab".repeat(32)).unwrap();
        let s = c.seal(b"sk_live_secret", b"tenant1:pay").unwrap();
        assert!(!s.windows(6).any(|w| w == b"secret"));
        assert_eq!(c.open(&s, b"tenant1:pay").unwrap(), b"sk_live_secret");
        assert!(c.open(&s, b"tenant2:pay").is_err());
    }
    #[test]
    fn bad_key_is_rejected() {
        assert!(Crypto::new("zz").is_err());
        assert!(Crypto::new("abcd").is_err());
    }
}
