use qwak_core::get_core_message;

#[tauri::command]
fn greet_core() -> String {
    get_core_message()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_log::Builder::default().build())
        .invoke_handler(tauri::generate_handler![greet_core])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
