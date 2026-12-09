use sha2::{Digest, Sha256};

/// Hashes a secret token for storage, so a leaked table doesn't leak usable tokens.
pub fn hash(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}
