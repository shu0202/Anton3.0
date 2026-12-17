//! The Anton desktop app. The user interface calls the commands in this file.

pub mod export;
pub mod piece;
mod process;
pub mod program;
pub mod rules;
pub mod solver;
pub mod store;
pub mod tools;

use export::Instrument;
use piece::Piece;
use process::Jobs;
use program::ComposeRequest;
use solver::Diagnosis;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use store::{Entry, Settings, Theme};
use tauri::{AppHandle, Manager, RunEvent, State};
use tools::{Tool, ToolStatus};

type Result<T> = std::result::Result<T, String>;

pub struct App {
    settings: Mutex<Settings>,
    settings_file: PathBuf,
    jobs: Jobs,
}

impl App {
    pub fn new(settings_file: PathBuf, music: &std::path::Path) -> Self {
        Self { settings: Mutex::new(Settings::load(&settings_file, music)), settings_file, jobs: Jobs::default() }
    }

    fn lock(&self) -> MutexGuard<'_, Settings> {
        self.settings.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn settings(&self) -> Settings {
        self.lock().clone()
    }

    fn change(&self, edit: impl FnOnce(&mut Settings)) -> Result<Settings> {
        let mut settings = self.lock();
        let mut next = settings.clone();
        edit(&mut next);
        next.save(&self.settings_file)?;
        *settings = next.clone();
        Ok(next)
    }

    pub fn compose(&self, request: &ComposeRequest) -> Result<Piece> {
        let settings = self.settings();
        let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.subsec_nanos());
        let mut piece = solver::compose(&settings.tools, request, seed, &self.jobs.start())?;
        store::save_new(&settings.composed_folder, &mut piece)?;
        Ok(piece)
    }

    pub fn diagnose(&self, mut piece: Piece) -> Result<Diagnosis> {
        piece.lay_out()?;
        solver::diagnose(&self.settings().tools, &piece, &self.jobs.start())
    }
}

/// Runs slow work away from the thread that draws the window.
async fn in_background<T: Send + 'static>(work: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T> {
    tauri::async_runtime::spawn_blocking(work).await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn get_settings(app: State<App>) -> Settings {
    app.settings()
}

#[tauri::command]
fn set_theme(app: State<App>, theme: Theme) -> Result<Settings> {
    app.change(|s| s.theme = theme)
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Folder {
    Composed,
    Diagnose,
}

#[tauri::command]
fn set_folder(app: State<App>, folder: Folder, path: PathBuf) -> Result<Settings> {
    app.change(|s| match folder {
        Folder::Composed => s.composed_folder = path,
        Folder::Diagnose => s.diagnose_folder = path,
    })
}

#[tauri::command]
fn set_tool(app: State<App>, tool: Tool, path: PathBuf) -> Result<Settings> {
    app.change(|s| s.tools.set(tool, path))
}

#[tauri::command]
async fn list_tools(app: AppHandle) -> Result<Vec<ToolStatus>> {
    in_background(move || Ok(app.state::<App>().settings().tools.status())).await
}

#[tauri::command]
async fn list_pieces(app: AppHandle) -> Result<Vec<Entry>> {
    in_background(move || Ok(store::library(&app.state::<App>().settings()))).await
}

#[tauri::command]
async fn open_piece(path: PathBuf) -> Result<Piece> {
    in_background(move || store::open(&path)).await
}

#[tauri::command]
async fn save_piece(app: AppHandle, mut piece: Piece) -> Result<Piece> {
    in_background(move || {
        piece.lay_out()?;
        store::save_new(&app.state::<App>().settings().diagnose_folder, &mut piece)?;
        Ok(piece)
    })
    .await
}

#[tauri::command]
async fn compose(app: AppHandle, request: ComposeRequest) -> Result<Piece> {
    in_background(move || app.state::<App>().compose(&request)).await
}

#[tauri::command]
async fn diagnose(app: AppHandle, piece: Piece) -> Result<Diagnosis> {
    in_background(move || app.state::<App>().diagnose(piece)).await
}

#[tauri::command]
fn stop(app: State<App>) {
    app.jobs.stop_all();
}

#[tauri::command]
async fn export_pdf(app: AppHandle, mut piece: Piece, path: PathBuf) -> Result<()> {
    in_background(move || {
        let app = app.state::<App>();
        piece.lay_out()?;
        export::pdf(&app.settings().tools, &piece, &path, &app.jobs.start())
    })
    .await
}

#[tauri::command]
async fn export_wav(app: AppHandle, mut piece: Piece, path: PathBuf, instrument: Instrument, tempo: f64) -> Result<()> {
    in_background(move || {
        let app = app.state::<App>();
        piece.lay_out()?;
        export::wav(&app.settings().tools, &piece, instrument, tempo, &path, &app.jobs.start())
    })
    .await
}

#[tauri::command]
fn show_file(path: PathBuf) -> Result<()> {
    tauri_plugin_opener::reveal_item_in_dir(path).map_err(|e| e.to_string())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let paths = app.path();
            let music = paths.audio_dir().or_else(|_| paths.home_dir())?;
            let settings_file = paths.app_config_dir()?.join("settings.json");
            app.manage(App::new(settings_file, &music));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            set_theme,
            set_folder,
            set_tool,
            list_tools,
            list_pieces,
            open_piece,
            save_piece,
            compose,
            diagnose,
            stop,
            export_pdf,
            export_wav,
            show_file,
        ])
        .build(tauri::generate_context!())
        .expect("the app could not start")
        .run(|app, event| {
            if matches!(event, RunEvent::Exit) {
                // Give the jobs time to stop the solver, or it continues after the app closes.
                app.state::<App>().jobs.stop_all();
                std::thread::sleep(Duration::from_millis(60));
            }
        });
}
