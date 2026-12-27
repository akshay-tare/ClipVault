use crate::core::error::{CoreError, CoreResult};
use directories::ProjectDirs;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub root_dir: PathBuf,
    pub database_dir: PathBuf,
    pub database_file: PathBuf,
    pub attachments_dir: PathBuf,
    pub thumbnails_dir: PathBuf,
    pub logs_dir: PathBuf,
    pub temp_dir: PathBuf,
}

impl AppPaths {
    pub fn resolve_default() -> CoreResult<Self> {
        let project_dirs = ProjectDirs::from("app", "clipvault", "ClipVault")
            .ok_or_else(|| CoreError::Storage("Could not resolve OS app data directory.".into()))?;
        Self::from_root(project_dirs.data_local_dir().to_path_buf())
    }

    pub fn from_root(root_dir: PathBuf) -> CoreResult<Self> {
        let database_dir = root_dir.join("database");
        let database_file = database_dir.join("clipvault.sqlite3");
        let attachments_dir = root_dir.join("attachments");
        let thumbnails_dir = root_dir.join("thumbnails");
        let logs_dir = root_dir.join("logs");
        let temp_dir = root_dir.join("temp");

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
