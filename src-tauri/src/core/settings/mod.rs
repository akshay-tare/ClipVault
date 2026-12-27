//! Application settings domain module for ClipVault.
//!
//! Groups the persisted [`models::AppSettings`] struct, its platform-aware
//! defaults, DTO conversions, and [`validation::validate_settings`] invariants.

/// Strongly typed application settings struct and DTO mapping helpers.
pub mod models;
/// Input validation rules for user-configurable settings and shortcuts.
pub mod validation;
