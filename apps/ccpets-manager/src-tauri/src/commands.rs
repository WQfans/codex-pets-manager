use crate::claude::{install_hooks, integration_status, ClaudeIntegrationStatus};
use crate::history::{read_download_history, DownloadHistory};
use crate::installer::{
    import_pet_folder, install_from_command_with_manifest, reinstall_with_manifest, uninstall_pet_in_root,
    InstallOutcome,
};
use crate::inventory::{scan_installed_pets_in_dir, InstalledPet};
use crate::manifest::fetch_manifest;
use crate::paths;
use crate::state::{
    read_config, read_recent_events, read_state, record_hook_event, select_active_pet, write_config,
    CcpetsConfig, CcpetsEvent, CcpetsState,
};
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

#[tauri::command]
pub fn scan_pets() -> Result<Vec<InstalledPet>, String> {
    scan_installed_pets_in_dir(&paths::ccpets_pets_dir()?).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn scan_codex_pets() -> Result<Vec<InstalledPet>, String> {
    scan_installed_pets_in_dir(&paths::codex_pets_dir()?).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn install_from_petdex_command(command: String) -> Result<InstallOutcome, String> {
    let manifest = fetch_manifest().map_err(|err| err.to_string())?;
    install_from_command_with_manifest(
        &command,
        &manifest,
        &paths::ccpets_pets_dir()?,
        &paths::history_path()?,
    )
    .map_err(|err| err.to_string())
}

#[tauri::command]
pub fn install_from_petdex_slug(slug: String) -> Result<InstallOutcome, String> {
    install_from_petdex_command(format!("petdex install {slug}"))
}

#[tauri::command]
pub fn import_pet(path: String) -> Result<InstallOutcome, String> {
    import_pet_folder(
        &PathBuf::from(path),
        &paths::ccpets_pets_dir()?,
        &paths::history_path()?,
    )
    .map_err(|err| err.to_string())
}

#[tauri::command]
pub fn reinstall_pet(slug: String) -> Result<InstallOutcome, String> {
    let manifest = fetch_manifest().map_err(|err| err.to_string())?;
    reinstall_with_manifest(
        &slug,
        &manifest,
        &paths::ccpets_pets_dir()?,
        &paths::history_path()?,
    )
    .map_err(|err| err.to_string())
}

#[tauri::command]
pub fn uninstall_pet(slug: String) -> Result<(), String> {
    uninstall_pet_in_root(&slug, &paths::ccpets_pets_dir()?, &paths::history_path()?)
        .map_err(|err| err.to_string())
}

#[tauri::command]
pub fn select_pet(slug: String) -> Result<(), String> {
    select_active_pet(&paths::config_path()?, &paths::state_path()?, &slug).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn get_config() -> Result<CcpetsConfig, String> {
    read_config(&paths::config_path()?).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn save_config(config: CcpetsConfig) -> Result<(), String> {
    write_config(&paths::config_path()?, &config).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn get_state() -> Result<CcpetsState, String> {
    read_state(&paths::state_path()?).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn handle_hook_event(event: String) -> Result<CcpetsState, String> {
    record_hook_event(&paths::state_path()?, &paths::events_path()?, &event).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn recent_events() -> Result<Vec<CcpetsEvent>, String> {
    read_recent_events(&paths::events_path()?, 50).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn read_history() -> Result<DownloadHistory, String> {
    read_download_history(&paths::history_path()?).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn claude_status() -> Result<ClaudeIntegrationStatus, String> {
    Ok(integration_status(&paths::claude_settings_path()?))
}

#[tauri::command]
pub fn install_claude_hooks(ccpets_command: Option<String>) -> Result<ClaudeIntegrationStatus, String> {
    let command = ccpets_command.unwrap_or_else(|| "ccpets".to_owned());
    install_hooks(&paths::claude_settings_path()?, &command).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn show_overlay(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("overlay") {
        window.show().map_err(|err| err.to_string())?;
        window.set_focus().map_err(|err| err.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn hide_overlay(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("overlay") {
        window.hide().map_err(|err| err.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn open_pet_folder(slug: String) -> Result<(), String> {
    let path = paths::ccpets_pets_dir()?.join(slug);
    open::that(path).map_err(|err| err.to_string())
}
