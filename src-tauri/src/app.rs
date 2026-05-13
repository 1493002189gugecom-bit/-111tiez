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

    let repo = Repository::open(&data_dir.join("clipboard.db"))
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::Other, err))?;

    app.manage(AppState { repo, data_dir });

    Ok(())
}
