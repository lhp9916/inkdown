mod commands;
mod core;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::open_document,
            commands::startup_file_path,
            commands::save_document,
            commands::search_document,
            commands::search_text,
            commands::extract_outline,
            commands::resolve_local_asset,
            commands::load_app_data,
            commands::save_app_data
        ])
        .run(tauri::generate_context!())
        .expect("failed to run RS Markdown");
}
