use std::time::{SystemTime, UNIX_EPOCH};

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Sha256, Digest};

use crate::error::AppResult;

use self::TokenError::{BadSignature, Expired, Malformed};
use super::{db, dto::TokensDto};

pub const ACCESS_TTL_SECS: i64 = 15 * 60; // 15 mins

pub fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
}

type HmacSha256 = Hmac<Sha256>;

#[derive(Serialize, Deserialize)]
pub struct Claims {
    pub sub: i64, // user id
    pub exp: i64, // unix expiration time
}

#[derive(Debug)]
pub enum TokenError {
    Malformed,
    BadSignature,
    Expired,
}

pub fn fingerprint(token: &str) -> String {
    hex::encode(&hash_token(token)[..4])
}

pub fn new_access_token(claims: &Claims, secret: &[u8]) -> String {
    let header = URL_SAFE_NO_PAD.encode(r#"{"alg":"HS256","typ":"JWT"}"#);
    let payload = URL_SAFE_NO_PAD.encode(
        serde_json::to_vec(claims)
            .expect("claims serialize")
    );
    let signing_input = format!("{header}.{payload}");

    let mut mac = HmacSha256::new_from_slice(secret)
        .expect("HMAC accepts any key size");

    mac.update(signing_input.as_bytes());
    let signature = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());

    format!("{signing_input}.{signature}")
}

pub fn verify_access(
    token: &str, 
    secret: &[u8],
    now: i64,
) -> Result<Claims, TokenError> {
    let (signing_input, signature) = token.rsplit_once('.').ok_or(Malformed)?;
    let sig_decoded = URL_SAFE_NO_PAD.decode(signature).map_err(|_| Malformed)?;
    let mut mac = HmacSha256::new_from_slice(secret)
        .expect("HMAC accepts any key size");

    mac.update(signing_input.as_bytes());
    mac.verify_slice(&sig_decoded).map_err(|_| BadSignature)?;

    let (_, payload) = signing_input.split_once('.').ok_or(Malformed)?;
    let payload_decoded = URL_SAFE_NO_PAD.decode(payload).map_err(|_| Malformed)?;
    let claims = serde_json::from_slice::<Claims>(&payload_decoded).map_err(|_| Malformed)?;
    
    if claims.exp > now {
        Ok(claims)
    } else {
        Err(Expired)
    }
}

pub fn new_refresh_token() -> anyhow::Result<(String, Vec<u8>)> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes)?;
    let token = hex::encode(bytes);

    Ok((token.clone(), hash_token(&token)))
}

pub fn hash_token(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}

/// Stores a new refresh token and signs an access token for `user_id`.
/// Pass the pool, or `&mut *tx` to run inside a transaction.
pub async fn issue_tokens(
    executor: impl sqlx::PgExecutor<'_>,
    user_id: i64,
    secret: &[u8],
) -> AppResult<TokensDto> {
    let (refresh_token, refresh_hash) = new_refresh_token()?;

    db::insert_refresh_token(executor, &refresh_hash, user_id).await?;

    let claims = Claims {
        sub: user_id,
        exp: unix_now() + ACCESS_TTL_SECS,
    };
    let access_token = new_access_token(&claims, secret);

    Ok(TokensDto {
        access_token,
        refresh_token,
        expires_in: ACCESS_TTL_SECS,
    })
}