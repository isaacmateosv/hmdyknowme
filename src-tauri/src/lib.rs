mod download;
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

    /// Si el disco falla, la partida sigue en memoria.
    fn persist(&self, engine: &Engine) {
        if let Err(error) = storage::write(&self.path, engine.save()) {
            eprintln!("no se pudo guardar la partida: {error}");
        }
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
    app.persist(&engine);
    Ok(view)
}

#[derive(serde::Serialize)]
struct Updated {
    view: View,
    added: usize,
}

/// Única conexión de la app: solo ocurre cuando alguien toca el botón.
#[tauri::command]
async fn update_cards(app: State<'_, App>) -> Result<Updated, String> {
    let pack = tauri::async_runtime::spawn_blocking(download::pack)
        .await
        .map_err(|e| e.to_string())??;
    let mut engine = app.engine();
    let added = engine.add_pack(pack);
    app.persist(&engine);
    Ok(Updated {
        view: engine.view(),
        added,
    })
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
        .invoke_handler(tauri::generate_handler![load, dispatch, update_cards])
        .run(tauri::generate_context!())
        .expect("no se pudo iniciar la aplicación");
}
