use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Serialize, Deserialize)]
struct EntradaArchivo {
    nombre: String,
    es_directorio: bool,
    ruta: String,
}

#[tauri::command]
fn leer_directorio(ruta: String) -> Result<Vec<EntradaArchivo>, String> {
    let entradas = fs::read_dir(&ruta).map_err(|e| e.to_string())?;
    let mut archivos = vec![];

    for entrada in entradas {
        let entrada = entrada.map_err(|e| e.to_string())?;
        let metadata = entrada.metadata().map_err(|e| e.to_string())?;
        let nombre = entrada.file_name().to_string_lossy().to_string();
        let ruta_completa = entrada.path().to_string_lossy().to_string();

        archivos.push(EntradaArchivo {
            nombre,
            es_directorio: metadata.is_dir(),
            ruta: ruta_completa,
        });
    }

    archivos.sort_by(|a, b| {
        b.es_directorio
            .cmp(&a.es_directorio)
            .then(a.nombre.to_lowercase().cmp(&b.nombre.to_lowercase()))
    });

    Ok(archivos)
}

#[tauri::command]
fn obtener_home() -> String {
    std::env::var("HOME").unwrap_or_else(|_| "/home".to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![leer_directorio, obtener_home])
        .run(tauri::generate_context!())
        .expect("error al correr tauri");
}