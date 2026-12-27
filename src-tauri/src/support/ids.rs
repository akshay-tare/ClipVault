//! Public identifier generation helpers for ClipVault entities.
//!
//! Generates opaque UUID v4 strings safe to expose to the frontend and store
//! in manifests without leaking internal database row IDs.

use uuid::Uuid;

/// Generates a new random UUID v4 string for use as a public identifier.
///
/// Outputs: a hyphenated lowercase UUID string (e.g., for vault or item IDs).
pub fn new_public_id() -> String {
    Uuid::new_v4().to_string()
}
