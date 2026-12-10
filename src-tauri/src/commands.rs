//! What the window can ask of the app. Each command is a thin wrapper around core.rs; work that
//! reads or writes the memory stick runs off the window's thread, so the window never freezes
//! while a slow stick answers.

use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::core::{self, Core, Status};
use crate::plugins::{Place, Style};
use crate::settings_file::Tuning;
use crate::stick::Stick;

async fn off_thread<T: Send + 'static>(work: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(work).await.map_err(|e| e.to_string())?
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppState {
    version: &'static str,
    /// The system the app runs on: `windows`, `macos` or `linux`.
    system: &'static str,
    /// What its file manager is called: `File Explorer`, `Finder`, `the file manager`.
    file_manager: &'static str,
    sticks: Vec<Stick>,
    /// Whether this program has the PSP's files to install.
    can_install: bool,
    /// Where the copies of changed files are kept.
    backups: String,
}

#[tauri::command]
pub async fn get_state(core: State<'_, Core>) -> Result<AppState, String> {
    let core = core.inner().clone();
    off_thread(move || {
        Ok(AppState {
            version: env!("CARGO_PKG_VERSION"),
            system: std::env::consts::OS,
            file_manager: crate::os::FILE_MANAGER,
            sticks: core.sticks(),
            can_install: core.can_install(),
            backups: core::backups().to_string_lossy().into_owned(),
        })
    })
    .await
}

#[tauri::command]
pub async fn status(core: State<'_, Core>, root: String) -> Result<Status, String> {
    let core = core.inner().clone();
    off_thread(move || core.status(&root)).await
}

#[tauri::command]
pub async fn install(core: State<'_, Core>, root: String, home: bool, style: Option<Style>) -> Result<Status, String> {
    let core = core.inner().clone();
    off_thread(move || core.install(&root, home, style)).await
}

#[tauri::command]
pub async fn set_place(core: State<'_, Core>, root: String, place: Place, on: bool, style: Option<Style>) -> Result<Status, String> {
    let core = core.inner().clone();
    off_thread(move || core.set_place(&root, place, on, style)).await
}

#[tauri::command]
pub async fn turn_off(core: State<'_, Core>, root: String) -> Result<Status, String> {
    let core = core.inner().clone();
    off_thread(move || core.turn_off(&root)).await
}

#[tauri::command]
pub async fn remove(core: State<'_, Core>, root: String) -> Result<Status, String> {
    let core = core.inner().clone();
    off_thread(move || core.remove(&root)).await
}

#[tauri::command]
pub async fn save_tuning(core: State<'_, Core>, root: String, tuning: Tuning) -> Result<Status, String> {
    let core = core.inner().clone();
    off_thread(move || core.save_tuning(&root, tuning)).await
}

/// Asks for a folder to use as a memory stick. `None` if the user closed the dialog.
#[tauri::command]
pub async fn open_folder(app: AppHandle, core: State<'_, Core>) -> Result<Option<Stick>, String> {
    let core = core.inner().clone();
    let dialog = app.dialog().file().set_title("Choose a memory stick folder (it has a PSP folder in it)");
    off_thread(move || match dialog.blocking_pick_folder().and_then(|folder| folder.into_path().ok()) {
        Some(folder) => core.add_folder(&folder).map(Some),
        None => Ok(None),
    })
    .await
}

/// Opens the folder of copies in the file manager.
#[tauri::command]
pub async fn show_backups() -> Result<(), String> {
    off_thread(|| {
        let dir = core::backups();
        std::fs::create_dir_all(&dir).map_err(|e| format!("The folder for copies could not be made: {e}"))?;
        crate::os::reveal(&dir)
    })
    .await
}
