use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

/// Read the contents of a file.
#[tauri::command]
fn read_file(path: String) -> Result<String, String> {
    // TODO: replace with a `Result<String, tauri::ipc::Response>`.
    // https://v2.tauri.app/develop/calling-rust/#returning-array-buffers

    fs::read_to_string(path).map_err(|e| format!("Error reading file: {}", e))
}

/// Save some content to a file.
#[tauri::command]
fn write_file(path: String, content: String) -> Result<(), String> {
    save_file_atomic(path, &content).map_err(|e| format!("Error writing file: {}", e))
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
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![read_file, write_file])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
