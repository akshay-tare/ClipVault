//! Filesystem path resolution for ClipVault's local data directories.
//!
//! Centralizes where ClipVault stores its SQLite database, encrypted binary
//! attachments, thumbnails, logs, and staging files so every subsystem agrees
//! on the same directory layout.

use crate::core::error::{CoreError, CoreResult};
use directories::ProjectDirs;
use std::fs;
use std::path::PathBuf;

/// Resolved filesystem paths for a ClipVault data directory tree.
#[derive(Debug, Clone)]
pub struct AppPaths {
    /// Root application data directory (e.g. `%LOCALAPPDATA%\ClipVault` on Windows).
    pub root_dir: PathBuf,
    /// Directory containing the SQLite/SQLCipher database file and WAL sidecars.
    pub database_dir: PathBuf,
    /// Full path to the primary `clipvault.sqlite3` database file.
    pub database_file: PathBuf,
    /// Directory holding binary image attachments (encrypted with `CVE1` when locked/vaulted).
    pub attachments_dir: PathBuf,
    /// Directory reserved for generated thumbnail previews.
    pub thumbnails_dir: PathBuf,
    /// Directory for application log files.
    pub logs_dir: PathBuf,
    /// Directory for temporary staging files used during atomic writes.
    pub temp_dir: PathBuf,
}

impl AppPaths {
    /// Resolves the OS-standard local data directory for ClipVault and creates
    /// any missing subdirectories.
    ///
    /// Returns `CoreError::Storage` if the platform data directory cannot be
    /// determined or if directory creation fails.
    pub fn resolve_default() -> CoreResult<Self> {
        // ProjectDirs follows OS conventions (LocalAppData on Windows,
        // Application Support on macOS, XDG_DATA_HOME on Linux).
        let project_dirs = ProjectDirs::from("app", "clipvault", "ClipVault")
            .ok_or_else(|| CoreError::Storage("Could not resolve OS app data directory.".into()))?;
        Self::from_root(project_dirs.data_local_dir().to_path_buf())
    }

    /// Builds an `AppPaths` layout rooted at `root_dir`, creating every
    /// required subdirectory on disk if it does not already exist.
    ///
    /// Returns `CoreError::Storage` if any directory cannot be created.
    pub fn from_root(root_dir: PathBuf) -> CoreResult<Self> {
        let database_dir = root_dir.join("database");
        let database_file = database_dir.join("clipvault.sqlite3");
        let attachments_dir = root_dir.join("attachments");
        let thumbnails_dir = root_dir.join("thumbnails");
        let logs_dir = root_dir.join("logs");
        let temp_dir = root_dir.join("temp");

        // Ensure the entire directory tree exists before the database or
        // attachment writer tries to create files inside it.
        for dir in [
            &root_dir,
            &database_dir,
            &attachments_dir,
            &thumbnails_dir,
            &logs_dir,
            &temp_dir,
        ] {
            fs::create_dir_all(dir)
                .map_err(|e| CoreError::Storage(format!("Failed to create app directory: {e}")))?;
        }

        Ok(Self {
            root_dir,
            database_dir,
            database_file,
            attachments_dir,
            thumbnails_dir,
            logs_dir,
            temp_dir,
        })
    }
}
