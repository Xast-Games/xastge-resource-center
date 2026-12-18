use argon2::{
    Argon2,
    password_hash::{Error::PasswordInvalid, PasswordHasher, PasswordVerifier, phc::PasswordHash},
};

pub async fn hash_password(password: String) -> anyhow::Result<String> {
    let hashed = tokio::task::spawn_blocking(move || {
        Argon2::default()
            .hash_password(password.as_bytes())
            .map(|h| h.to_string())
    }).await??;

    Ok(hashed)
}

pub async fn verify_password(
    password: String,
    stored_hash: String,
) -> anyhow::Result<bool> {
    tokio::task::spawn_blocking(move || {
        let parsed = PasswordHash::new(&stored_hash)?;

        match Argon2::default().verify_password(password.as_bytes(), &parsed) {
            Ok(_) =>
                Ok(true),

            Err(PasswordInvalid) =>
                Ok(false),

            Err(e) =>
                Err(e.into()),
        }
    }).await?
}
