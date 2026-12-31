mod storage;

use cmc_core::{Action, Engine, GameError, View};
use std::{
    path::PathBuf,
    sync::{Mutex, MutexGuard, PoisonError},
};
use tauri::{Manager, State};

struct App {
    engine: Mutex<Engine>,
    path: PathBuf,
}

impl App {
    fn engine(&self) -> MutexGuard<'_, Engine> {
        self.engine.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[tauri::command]
fn load(app: State<App>) -> View {
    app.engine().view()
}

#[tauri::command]
fn dispatch(app: State<App>, action: Action) -> Result<View, GameError> {
    let mut engine = app.engine();
    let view = engine.dispatch(action)?;
    // Si el disco falla, la partida sigue en memoria
    if let Err(error) = storage::write(&app.path, engine.save()) {
        eprintln!("no se pudo guardar la partida: {error}");
    }
    Ok(view)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .setup(|app| {
            let path = app.path().app_data_dir()?.join("save.json");
            let engine = Mutex::new(Engine::new(storage::read(&path)));
            app.manage(App { engine, path });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![load, dispatch])
        .run(tauri::generate_context!())
        .expect("no se pudo iniciar la aplicación");
}
