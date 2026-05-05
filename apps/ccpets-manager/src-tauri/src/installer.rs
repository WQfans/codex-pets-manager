use crate::history::{append_history_event, DownloadHistoryEvent, HistoryAction};
use crate::manifest::{find_pet, sprite_extension, ManifestPet, PetdexManifest, PETDEX_URL};
use crate::parser::{is_safe_slug, parse_install_slug, ParseCommandError};
use chrono::Utc;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum InstallError {
    #[error("{0}")]
    Parse(#[from] ParseCommandError),
    #[error("pet slug not found in Petdex manifest")]
    NotFound,
    #[error("unsafe pet path")]
    UnsafePath,
    #[error("failed to create pet directory: {0}")]
    CreateDir(String),
    #[error("failed to download asset: {0}")]
    Download(String),
    #[error("failed to write asset: {0}")]
    Write(String),
    #[error("failed to uninstall pet: {0}")]
    Uninstall(String),
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallOutcome {
    pub slug: String,
    pub display_name: String,
    pub pet_dir: String,
    pub history_warning: Option<String>,
}

pub fn install_from_command_with_manifest(
    command: &str,
    manifest: &PetdexManifest,
    pets_root: &Path,
    history_path: &Path,
) -> Result<InstallOutcome, InstallError> {
    let slug = parse_install_slug(command)?;
    let pet = find_pet(manifest, &slug).map_err(|_| InstallError::NotFound)?;
    install_manifest_pet(pet, pets_root, history_path, HistoryAction::Install, Some(command))
}

pub fn reinstall_with_manifest(
    slug: &str,
    manifest: &PetdexManifest,
    pets_root: &Path,
    history_path: &Path,
) -> Result<InstallOutcome, InstallError> {
    if !is_safe_slug(slug) {
        return Err(InstallError::UnsafePath);
    }
    let pet = find_pet(manifest, slug).map_err(|_| InstallError::NotFound)?;
    install_manifest_pet(pet, pets_root, history_path, HistoryAction::Reinstall, None)
}

pub fn uninstall_pet_in_root(
    slug: &str,
    pets_root: &Path,
    history_path: &Path,
) -> Result<(), InstallError> {
    let pet_dir = safe_pet_dir(pets_root, slug)?;
    if !pet_dir.exists() {
        return Err(InstallError::Uninstall("pet is not installed".to_owned()));
    }

    fs::remove_dir_all(&pet_dir).map_err(|err| InstallError::Uninstall(err.to_string()))?;
    let _ = append_history_event(
        history_path,
        DownloadHistoryEvent {
            slug: slug.to_owned(),
            display_name: None,
            action: HistoryAction::Uninstall,
            timestamp: Utc::now(),
            pet_dir: pet_dir.to_string_lossy().into_owned(),
            source_command: None,
            source_url: Some(format!("{PETDEX_URL}/pets/{slug}")),
        },
    );
    Ok(())
}

pub fn safe_pet_dir(pets_root: &Path, slug: &str) -> Result<PathBuf, InstallError> {
    if !is_safe_slug(slug) {
        return Err(InstallError::UnsafePath);
    }

    let pet_dir = pets_root.join(slug);
    if pet_dir.parent() != Some(pets_root) {
        return Err(InstallError::UnsafePath);
    }
    Ok(pet_dir)
}

fn install_manifest_pet(
    pet: &ManifestPet,
    pets_root: &Path,
    history_path: &Path,
    action: HistoryAction,
    source_command: Option<&str>,
) -> Result<InstallOutcome, InstallError> {
    let pet_dir = safe_pet_dir(pets_root, &pet.slug)?;
    fs::create_dir_all(&pet_dir).map_err(|err| InstallError::CreateDir(err.to_string()))?;

    let pet_json = download_bytes(&pet.pet_json_url)?;
    let spritesheet = download_bytes(&pet.spritesheet_url)?;
    let sprite_ext = sprite_extension(&pet.spritesheet_url);

    fs::write(pet_dir.join("pet.json"), pet_json).map_err(|err| InstallError::Write(err.to_string()))?;
    fs::write(pet_dir.join(format!("spritesheet.{sprite_ext}")), spritesheet)
        .map_err(|err| InstallError::Write(err.to_string()))?;

    let history_warning = append_history_event(
        history_path,
        DownloadHistoryEvent {
            slug: pet.slug.clone(),
            display_name: Some(pet.display_name.clone()),
            action,
            timestamp: Utc::now(),
            pet_dir: pet_dir.to_string_lossy().into_owned(),
            source_command: source_command.map(str::to_owned),
            source_url: Some(format!("{PETDEX_URL}/pets/{}", pet.slug)),
        },
    )
    .err()
    .map(|err| err.to_string());

    Ok(InstallOutcome {
        slug: pet.slug.clone(),
        display_name: pet.display_name.clone(),
        pet_dir: pet_dir.to_string_lossy().into_owned(),
        history_warning,
    })
}

pub fn import_pet_folder(
    source_dir: &Path,
    pets_root: &Path,
    history_path: &Path,
) -> Result<InstallOutcome, InstallError> {
    let slug = source_dir
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or(InstallError::UnsafePath)?;
    if !is_safe_slug(slug) {
        return Err(InstallError::UnsafePath);
    }

    let pet_json_path = source_dir.join("pet.json");
    let webp_path = source_dir.join("spritesheet.webp");
    let png_path = source_dir.join("spritesheet.png");
    if !pet_json_path.exists() || (!webp_path.exists() && !png_path.exists()) {
        return Err(InstallError::Download(
            "folder must contain pet.json and spritesheet.webp or spritesheet.png".to_owned(),
        ));
    }

    let pet_dir = safe_pet_dir(pets_root, slug)?;
    fs::create_dir_all(&pet_dir).map_err(|err| InstallError::CreateDir(err.to_string()))?;
    fs::copy(&pet_json_path, pet_dir.join("pet.json")).map_err(|err| InstallError::Write(err.to_string()))?;
    let sprite_ext = if webp_path.exists() { "webp" } else { "png" };
    let source_sprite = if sprite_ext == "webp" { webp_path } else { png_path };
    fs::copy(source_sprite, pet_dir.join(format!("spritesheet.{sprite_ext}")))
        .map_err(|err| InstallError::Write(err.to_string()))?;

    let display_name = read_display_name(&pet_json_path).unwrap_or_else(|| slug.to_owned());
    let history_warning = append_history_event(
        history_path,
        DownloadHistoryEvent {
            slug: slug.to_owned(),
            display_name: Some(display_name.clone()),
            action: HistoryAction::Install,
            timestamp: Utc::now(),
            pet_dir: pet_dir.to_string_lossy().into_owned(),
            source_command: Some(format!("import {}", source_dir.to_string_lossy())),
            source_url: None,
        },
    )
    .err()
    .map(|err| err.to_string());

    Ok(InstallOutcome {
        slug: slug.to_owned(),
        display_name,
        pet_dir: pet_dir.to_string_lossy().into_owned(),
        history_warning,
    })
}

fn read_display_name(pet_json_path: &Path) -> Option<String> {
    let contents = fs::read_to_string(pet_json_path).ok()?;
    let value = serde_json::from_str::<serde_json::Value>(&contents).ok()?;
    value
        .get("displayName")
        .or_else(|| value.get("name"))
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned)
}

fn download_bytes(url: &str) -> Result<Vec<u8>, InstallError> {
    let response = ureq::get(url)
        .call()
        .map_err(|err| InstallError::Download(err.to_string()))?;
    let mut reader = response.into_reader();
    let mut bytes = Vec::new();
    reader
        .read_to_end(&mut bytes)
        .map_err(|err| InstallError::Download(err.to_string()))?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{create_dir_all, write};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(name: &str) -> PathBuf {
        let id = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("ccpets-{name}-{id}"))
    }

    #[test]
    fn safe_pet_dir_rejects_path_traversal() {
        let root = Path::new("/tmp/home/.codex/pets");

        assert!(safe_pet_dir(root, "boba").is_ok());
        assert!(safe_pet_dir(root, "../boba").is_err());
        assert!(safe_pet_dir(root, "Boba").is_err());
    }

    #[test]
    fn uninstall_removes_only_slug_directory() {
        let root = temp_dir("uninstall").join("pets");
        let history = temp_dir("history").join("downloads.json");
        let pet_dir = root.join("boba");
        create_dir_all(&pet_dir).unwrap();
        write(pet_dir.join("pet.json"), "{}").unwrap();

        uninstall_pet_in_root("boba", &root, &history).unwrap();

        assert!(!pet_dir.exists());
        assert!(history.exists());
    }
}
