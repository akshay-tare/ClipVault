//! Hexagonal architecture ports (traits) abstracting external OS boundaries.
//!
//! Keeps ClipVault's core and worker logic independent of Windows-specific APIs
//! by defining platform-agnostic interfaces in [`platform`].

pub mod platform;
