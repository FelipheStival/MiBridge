//! Port of `XiaomiAuthService.java`.
use aes::cipher::{KeyIvInit, StreamCipher};
use aes::Aes128;
use ccm::aead::{Aead, KeyInit};
use ccm::consts::{U12, U4};
use ccm::Ccm;
use hmac::{Hmac, Mac};
use sha2::Sha256;

/// AES-CCM with a 4-byte tag (`macSizeBits = 32`) and 12-byte nonce.
type Cipher = Ccm<Aes128, U4, U12>;
type Ctr = ctr::Ctr128BE<Aes128>;

#[derive(Clone, PartialEq)]
pub struct Keys {
    pub decryption_key: [u8; 16],
    pub encryption_key: [u8; 16],
    pub decryption_nonce: [u8; 4],
    pub encryption_nonce: [u8; 4],
}

/// Accepts 32 hex characters, with or without `0x`.
pub fn parse_auth_key(text: &str) -> Result<[u8; 16], String> {
    let text = text.trim();
    let hex = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")).unwrap_or(text);
    if hex.len() != 32 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("A chave precisa ter 32 caracteres hexadecimais (com ou sem 0x).".into());
    }
    let mut key = [0u8; 16];
    for (i, byte) in key.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).map_err(|e| e.to_string())?;
    }
    Ok(key)
}

pub fn hmac_sha256(key: &[u8], parts: &[&[u8]]) -> [u8; 32] {
    let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(key).expect("HMAC accepts any key length");
    for part in parts {
        mac.update(part);
    }
    mac.finalize().into_bytes().into()
}

/// `computeAuthStep3Hmac`: PRK = HMAC(key = phone||watch, secret), then 64 bytes of
/// expansion with "miwear-auth".
pub fn derive_block(secret: &[u8; 16], phone_nonce: &[u8], watch_nonce: &[u8]) -> [u8; 64] {
    let nonces = [phone_nonce, watch_nonce].concat();
    let prk = hmac_sha256(&nonces, &[secret]);
    let mut out = [0u8; 64];
    let mut previous: Vec<u8> = Vec::new();
    for (counter, chunk) in (1u8..).zip(out.chunks_mut(32)) {
        let block = hmac_sha256(&prk, &[&previous, b"miwear-auth", &[counter]]);
        chunk.copy_from_slice(&block[..chunk.len()]);
        previous = block.to_vec();
    }
    out
}

impl Keys {
    pub fn from_block(block: &[u8; 64]) -> Self {
        Keys {
            decryption_key: block[0..16].try_into().unwrap(),
            encryption_key: block[16..32].try_into().unwrap(),
            decryption_nonce: block[32..36].try_into().unwrap(),
            encryption_nonce: block[36..40].try_into().unwrap(),
        }
    }

    /// V1 / AuthStep3 encryption. Nonce: 4-byte salt, u32 zero, u32 counter (little-endian).
    pub fn encrypt_ccm(&self, counter: u32, data: &[u8]) -> Vec<u8> {
        let nonce = ccm_nonce(&self.encryption_nonce, counter);
        Cipher::new(&self.encryption_key.into())
            .encrypt(&nonce.into(), data)
            .expect("payload fits in AES-CCM")
    }

    /// V1 decryption. The Java code always uses counter 0 here.
    pub fn decrypt_ccm(&self, data: &[u8]) -> Option<Vec<u8>> {
        let nonce = ccm_nonce(&self.decryption_nonce, 0);
        Cipher::new(&self.decryption_key.into()).decrypt(&nonce.into(), data).ok()
    }

    /// V2: AES-CTR using the key as IV.
    pub fn encrypt_ctr(&self, data: &[u8]) -> Vec<u8> {
        ctr(&self.encryption_key, data)
    }

    pub fn decrypt_ctr(&self, data: &[u8]) -> Vec<u8> {
        ctr(&self.decryption_key, data)
    }
}

fn ccm_nonce(salt: &[u8; 4], counter: u32) -> [u8; 12] {
    let mut nonce = [0u8; 12];
    nonce[..4].copy_from_slice(salt);
    nonce[8..].copy_from_slice(&counter.to_le_bytes());
    nonce
}

fn ctr(key: &[u8; 16], data: &[u8]) -> Vec<u8> {
    let mut out = data.to_vec();
    Ctr::new(&(*key).into(), &(*key).into()).apply_keystream(&mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(b: &[u8]) -> String {
        b.iter().map(|b| format!("{b:02x}")).collect()
    }
    fn seq<const N: usize>(from: u8) -> [u8; N] {
        std::array::from_fn(|i| from + i as u8)
    }

    // Expected values come from a Java copy of computeAuthStep3Hmac (javax.crypto)
    // and from OpenSSL's aes-128-ccm (Node), not from this code.
    const BLOCK: &str = "d738074e6570abb50d001db70f497a37923e295e02aecb7619a8e1b9f574c9888676d22523869a15ee4340ac1bab5e35044aed283e7cace9aad41acb59fe75eb";

    fn keys() -> Keys {
        Keys::from_block(&derive_block(&seq(0), &seq::<16>(16), &seq::<16>(32)))
    }

    #[test]
    fn derivation_matches_java() {
        assert_eq!(hex(&derive_block(&seq(0), &seq::<16>(16), &seq::<16>(32))), BLOCK);
    }

    #[test]
    fn key_split_matches_java_offsets() {
        let k = keys();
        assert_eq!(hex(&k.decryption_key), &BLOCK[0..32]);
        assert_eq!(hex(&k.encryption_key), &BLOCK[32..64]);
        assert_eq!(hex(&k.decryption_nonce), &BLOCK[64..72]);
        assert_eq!(hex(&k.encryption_nonce), &BLOCK[72..80]);
    }

    #[test]
    fn handshake_hmacs_match_java() {
        let (k, phone, watch) = (keys(), seq::<16>(16), seq::<16>(32));
        assert_eq!(hex(&hmac_sha256(&k.decryption_key, &[&watch, &phone])), "17aa8eecac21d9d71cba6ea653d126d77abc2f4d0357f1cce01d433d40e42235");
        assert_eq!(hex(&hmac_sha256(&k.encryption_key, &[&phone, &watch])), "7e6e4d786282c1af4441b2ed315da93c8ae2c820a72df584d62315d73913a9dc");
    }

    #[test]
    fn ccm_matches_openssl() {
        assert_eq!(hex(&keys().encrypt_ccm(5, b"hello watch")), "46a3797f7bbc480706738dd261662d");
    }

    #[test]
    fn ctr_matches_java() {
        let out = keys().encrypt_ctr(b"hello watch, this is more than one block");
        assert_eq!(hex(&out), "d7812c501f980ed528fa938961dd215c99d35a391d5d69897fed30c3370e1631bbb564d9d4a0a668");
    }

    #[test]
    fn auth_key_parsing() {
        let expected = seq::<16>(0);
        assert_eq!(parse_auth_key("000102030405060708090a0b0c0d0e0f"), Ok(expected));
        assert_eq!(parse_auth_key(" 0x000102030405060708090A0B0C0D0E0F "), Ok(expected));
        assert!(parse_auth_key("0001").is_err());
        assert!(parse_auth_key("zz0102030405060708090a0b0c0d0e0f").is_err());
        assert!(parse_auth_key("ééééééééééééééééééééééééééééééé").is_err());
    }
}
