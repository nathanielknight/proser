use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn read_file<P: AsRef<Path>>(path: p) -> io::Result<String> {
    read_to_string(p)
}

/// Atomically save a UTF-8 string to a file.
///
/// Writes the content to a temporary file in /tmp, then atomically renames it
/// to the target path. This ensures the target file is never in a partially-written state.
pub fn save_file_atomic<P: AsRef<Path>>(path: P, content: &str) -> io::Result<()> {
    let target_path = path.as_ref();

    // Create a temporary file in /tmp
    let temp_path: PathBuf = format!(
        "/tmp/proser-{}-{}",
        std::process::id(),
        target_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("temp")
    )
    .into();

    // Write content to temporary file
    let mut temp_file = fs::File::create(&temp_path)?;
    temp_file.write_all(content.as_bytes())?;
    temp_file.sync_all()?;

    // Atomically rename temp file to target path
    fs::rename(&temp_path, target_path)?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
