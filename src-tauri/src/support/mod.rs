//! Small cross-cutting utility modules used across ClipVault.
//!
//! Currently provides an injectable wall-clock abstraction ([`clock`]) and
//! public identifier generation ([`ids`]).

pub mod clock;
pub mod ids;
