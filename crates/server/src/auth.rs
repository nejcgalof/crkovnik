use axum::{
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts},
};
use sha2::{Digest, Sha256};
use worker::send::SendFuture;

use crate::{
    AppState,
    error::{ApiError, ApiResult},
};

/// Brez znakov, ki jih je lahko zamenjati (0/O, 1/I/L).
const CODE_ALPHABET: &[u8; 31] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";

pub fn random_bytes<const N: usize>() -> ApiResult<[u8; N]> {
    let mut bytes = [0; N];
    getrandom::getrandom(&mut bytes).map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(bytes)
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn hash(secret: &str) -> String {
    hex(&Sha256::digest(secret.as_bytes()))
}

/// Naključna koda za ročni prepis.
pub fn random_code(length: usize) -> ApiResult<String> {
    let mut code = String::with_capacity(length);
    while code.len() < length {
        for byte in random_bytes::<32>()? {
            // Zavržemo ostanek, da so vsi znaki enako verjetni.
            if byte < 248 && code.len() < length {
                code.push(CODE_ALPHABET[usize::from(byte) % CODE_ALPHABET.len()].into());
            }
        }
    }
    Ok(code)
}

/// Igralec sme kodo vpisati z malimi črkami, presledki ali vezaji.
pub fn normalize_code(code: &str) -> String {
    code.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

/// Prijavljeni igralec.
pub struct Auth(pub crkovnik_core::api::Player);

impl FromRequestParts<AppState> for Auth {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let token = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or(ApiError::Unauthorized)?;
        let hash = hash(token);
        let db = state.db()?;
        SendFuture::new(async move {
            db.prepare("SELECT id, nickname FROM players WHERE token_hash = ?1")
                .bind(&[hash.into()])?
                .first(None)
                .await?
                .map(Auth)
                .ok_or(ApiError::Unauthorized)
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_survive_retyping() {
        assert_eq!(normalize_code(" abcd-efgh 2345 "), "ABCDEFGH2345");
    }

    #[test]
    fn hashes_are_hex_sha256() {
        assert!(hash("abc").starts_with("ba7816bf"));
        assert_eq!(hash("abc").len(), 64);
    }
}
