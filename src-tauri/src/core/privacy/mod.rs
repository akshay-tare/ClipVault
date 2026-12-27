//! Privacy controls for ClipVault's capture pipeline.
//!
//! Combines pre-capture gating (consent, pause/private mode, confidential flags,
//! and per-app exclusions) with best-effort secret pattern detection.

/// Gate policy deciding whether a clipboard event is allowed to be captured.
pub mod policy;
/// Best-effort regex checks for likely credentials, keys, and tokens.
pub mod sensitive_content;
