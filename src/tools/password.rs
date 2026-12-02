use anyhow::{Result, anyhow};
use argon2::{
  Argon2,
  password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};

pub fn hash_password(password: &str) -> Result<String> {
  let salt = SaltString::generate(&mut OsRng);
  Argon2::default()
    .hash_password(password.as_bytes(), &salt)
    .map(|hash| hash.to_string())
    .map_err(|e| anyhow!("Failed to hash password: {e}"))
}

pub fn verify_password(password: &str, stored: &str) -> bool {
  if stored.starts_with("$argon2") {
    let Ok(parsed_hash) = PasswordHash::new(stored) else {
      return false;
    };
    Argon2::default().verify_password(password.as_bytes(), &parsed_hash).is_ok()
  } else {
    // Legacy plaintext fallback for existing accounts before first login/update
    stored == password
  }
}

pub fn is_hashed(stored: &str) -> bool {
  stored.starts_with("$argon2")
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn hash_and_verify_argon2() {
    let hash = hash_password("secret123").unwrap();
    assert!(is_hashed(&hash));
    assert!(verify_password("secret123", &hash));
    assert!(!verify_password("wrong", &hash));
  }

  #[test]
  fn legacy_plaintext_fallback() {
    assert!(!is_hashed("plain123"));
    assert!(verify_password("plain123", "plain123"));
    assert!(!verify_password("wrong", "plain123"));
  }
}
