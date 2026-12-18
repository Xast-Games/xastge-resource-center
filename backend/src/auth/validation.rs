pub fn validate_email(email: &str) -> bool {
    email.parse::<lettre::Address>().is_ok()
}

pub const USERNAME_MIN_LEN: usize = 3;
pub const USERNAME_MAX_LEN: usize = 32;

/// Username must not contain @ and
/// must be between USERNAME_MIN_LEN and USERNAME_MAX_LEN
pub fn validate_username(username: &str) -> bool {
    (USERNAME_MIN_LEN..=USERNAME_MAX_LEN)
        .contains(&username.len())

    && username
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

pub const PASSWORD_MIN_LEN: usize = 8;
pub const PASSWORD_MAX_LEN: usize = 128;

/// Password must be contain: A-Z, a-z and 0-9
/// and be between PASSWORD_MIN_LEN and PASSWORD_MAX_LEN
pub fn validate_password(password: &str) -> bool {
    (PASSWORD_MIN_LEN..=PASSWORD_MAX_LEN)
        .contains(&password.len())

    && password.chars().any(char::is_numeric)
    && password.chars().any(char::is_uppercase)
    && password.chars().any(char::is_lowercase)
}
