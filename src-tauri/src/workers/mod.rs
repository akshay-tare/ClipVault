//! Background worker threads spawned during ClipVault startup.
//!
//! Currently houses [`capture_worker`], which monitors OS clipboard updates
//! and persists allowed items into the encrypted repository.

pub mod capture_worker;
