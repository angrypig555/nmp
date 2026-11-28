use rand::{RngExt, rng};
use sha2::Sha256;
use hmac::{Hmac, KeyInit, Mac};
use hex_literal::hex;

type HmacSha256 = Hmac<Sha256>;

const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789/*-+!%=(),?;.:-_*<>#&@$";
const PASSWORD_LEN: usize = 100;
const KEY_HEADER: &str = "NMP_KEY";

pub fn client_auth_hmac_sha256(nonce: [u8; 32], key: String) -> [u8; 32] {
    let mut mac = HmacSha256::new_from_slice(key.as_bytes()).expect("failed to generate mac");
    mac.update(&nonce);
    mac.finalize().into_bytes().into()
}

pub fn server_verify_auth_hmac_sha256(nonce: [u8; 32], key: String, code_bytes: &[u8]) -> bool {
    let mut mac = HmacSha256::new_from_slice(key.as_bytes()).expect("failed to generate mac");
    mac.update(&nonce);
    mac.verify_slice(&code_bytes[..]).is_ok()
}

pub fn generate_key() -> String{
    let mut rng = rand::rng();
    let key_rng: String = (0..PASSWORD_LEN)
        .map(|_| {
            let idx = rng.random_range(0..CHARSET.len());
            char::from(CHARSET[idx])
        })
        .collect();
    let key = format!("{KEY_HEADER}:{key_rng}");
    key
}

pub fn generate_nonce() -> [u8; 32] {
    let mut nonce = [0u8; 32];
    rng().fill(&mut nonce);
    nonce
}