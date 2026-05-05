pub mod claude;
pub mod commands;
pub mod history;
pub mod installer;
pub mod inventory;
pub mod manifest;
pub mod parser;
pub mod paths;
pub mod state;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::scan_pets,
            commands::scan_codex_pets,
            commands::install_from_petdex_command,
            commands::install_from_petdex_slug,
            commands::import_pet,
            commands::reinstall_pet,
            commands::uninstall_pet,
            commands::select_pet,
            commands::get_config,
            commands::save_config,
            commands::get_state,
            commands::handle_hook_event,
            commands::recent_events,
            commands::read_history,
            commands::claude_status,
            commands::install_claude_hooks,
            commands::show_overlay,
            commands::hide_overlay,
            commands::open_pet_folder,
        ])
        .run(tauri::generate_context!())
        .expect("failed to run CCPets");
}
