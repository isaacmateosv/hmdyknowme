//! Un solo archivo JSON en la carpeta de datos de la app.

use cmc_core::Save;
use std::{fs, io, path::Path};

/// Un archivo ilegible se aparta en vez de borrarse, y se empieza de cero.
pub fn read(path: &Path) -> Save {
    let Ok(json) = fs::read(path) else {
        return Save::default();
    };
    serde_json::from_slice(&json).unwrap_or_else(|error| {
        eprintln!("partida guardada ilegible: {error}");
        let _ = fs::rename(path, path.with_extension("corrupt.json"));
        Save::default()
    })
}

/// Escribe aparte y renombra: un corte a medias no daña lo guardado.
pub fn write(path: &Path, save: &Save) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let temp = path.with_extension("tmp");
    fs::write(&temp, serde_json::to_vec(save)?)?;
    fs::rename(&temp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_recovery() {
        let dir = std::env::temp_dir().join(format!("cmc-test-{}", std::process::id()));
        let path = dir.join("save.json");
        assert_eq!(read(&path), Save::default());

        let save = Save {
            names: vec!["Ana".into()],
            ..Save::default()
        };
        write(&path, &save).unwrap();
        assert_eq!(read(&path), save);

        fs::write(&path, "{ esto no es json").unwrap();
        assert_eq!(read(&path), Save::default());
        assert!(dir.join("save.corrupt.json").exists());
        fs::remove_dir_all(dir).unwrap();
    }
}
