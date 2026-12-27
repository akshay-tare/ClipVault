//! Desktop executable entry point for ClipVault.
//!
//! This thin binary wrapper delegates immediately to [`clipvault_lib::run`] so that
//! all application logic lives in the library crate (`lib.rs`) and can be shared
//! across desktop and potential mobile targets.

// Hide the extra console window in release builds on Windows while keeping it visible in debug mode.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

/// Launches the ClipVault Tauri application.
///
/// Side effects: initializes the encrypted vault, system tray, global shortcuts,
/// clipboard capture worker, and WebView windows via [`clipvault_lib::run`].
fn main() {
    clipvault_lib::run()
}
