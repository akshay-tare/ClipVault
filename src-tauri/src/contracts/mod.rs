//! Public IPC contract types shared between Rust and the WebView frontend.
//!
//! Defines JSON-serializable DTOs (`dto`), structured error payloads (`error`),
//! and revision-only invalidation events (`events`).

pub mod dto;
pub mod error;
pub mod events;
