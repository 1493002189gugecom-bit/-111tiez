use crate::repository::Repository;
use std::path::PathBuf;
use tauri::{App, Manager};

#[derive(Clone)]
pub struct AppState {
    pub repo: Repository,
    #[allow(dead_code)]
    pub data_dir: PathBuf,
}

pub fn setup(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    let data_dir = app.path().app_data_dir()?;
    std::fs::create_dir_all(&data_dir)?;
    std::fs::create_dir_all(data_dir.join("attachments"))?;

    let db_path = data_dir.join("clipboard.db");
    let repo = Repository::open(&db_path).map_err(|err| {
        std::io::Error::other(format!(
            "open SQLite repository at {}: {}",
            db_path.display(),
            err
        ))
    })?;

    app.manage(AppState { repo, data_dir });

    Ok(())
}
