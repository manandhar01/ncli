pub mod column_mappings;
pub mod entity_hash;
pub mod job_hash;
pub mod module_components;

use sha2::{Digest, Sha256};

/// First 32 lowercase hex chars of `sha256(input)`: the id format shared by
/// entity hashes, column mappings and the job registry.
pub fn short_hash(input: &str) -> String {
    let digest = Sha256::digest(input.as_bytes());
    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    hex[..32].to_string()
}
