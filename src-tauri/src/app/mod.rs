//! Application-layer runtime state shared across ClipVault.
//!
//! Houses [`state::AppState`], which coordinates the encrypted repository,
//! platform adapters, monitoring toggles, and vault lifecycle between Tauri
//! commands, tray/hotkey handlers, and the background capture worker.

pub mod state;
