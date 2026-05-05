use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum InventoryError {
    #[error("failed to read pets directory: {0}")]
    ReadRoot(String),
    #[error("failed to inspect pet directory: {0}")]
    Inspect(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PetStatus {
    Ready,
    Broken,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct InstalledPet {
    pub slug: String,
    pub display_name: Option<String>,
    pub path: String,
    pub spritesheet_type: Option<String>,
    pub status: PetStatus,
    pub problem: Option<String>,
    pub metadata: Option<Value>,
}

pub fn scan_installed_pets_in_dir(root: &Path) -> Result<Vec<InstalledPet>, InventoryError> {
    if !root.exists() {
        return Ok(Vec::new());
    }

    let entries = fs::read_dir(root).map_err(|err| InventoryError::ReadRoot(err.to_string()))?;
    let mut pets = Vec::new();

    for entry in entries {
        let entry = entry.map_err(|err| InventoryError::Inspect(err.to_string()))?;
        let file_type = entry
            .file_type()
            .map_err(|err| InventoryError::Inspect(err.to_string()))?;
        if !file_type.is_dir() {
            continue;
        }

        pets.push(inspect_pet_dir(&entry.path())?);
    }

    pets.sort_by(|a, b| a.slug.cmp(&b.slug));
    Ok(pets)
}

fn inspect_pet_dir(path: &Path) -> Result<InstalledPet, InventoryError> {
    let slug = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| InventoryError::Inspect("pet folder has invalid name".to_owned()))?
        .to_owned();

    let pet_json_path = path.join("pet.json");
    let webp_path = path.join("spritesheet.webp");
    let png_path = path.join("spritesheet.png");
    let spritesheet_type = if webp_path.exists() {
        Some("webp".to_owned())
    } else if png_path.exists() {
        Some("png".to_owned())
    } else {
        None
    };

    let (metadata, display_name, json_problem) = match fs::read_to_string(&pet_json_path) {
        Ok(contents) => match serde_json::from_str::<Value>(&contents) {
            Ok(value) => {
                let display_name = value
                    .get("displayName")
                    .or_else(|| value.get("name"))
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                (Some(value), display_name, None)
            }
            Err(err) => (None, None, Some(format!("invalid pet.json: {err}"))),
        },
        Err(_) => (None, None, Some("missing pet.json".to_owned())),
    };

    let problem = match (json_problem, spritesheet_type.as_ref()) {
        (Some(problem), None) => Some(format!("{problem}; missing spritesheet")),
        (Some(problem), Some(_)) => Some(problem),
        (None, None) => Some("missing spritesheet".to_owned()),
        (None, Some(_)) => None,
    };

    let status = if problem.is_some() {
        PetStatus::Broken
    } else {
        PetStatus::Ready
    };

    Ok(InstalledPet {
        slug,
        display_name,
        path: path.to_string_lossy().into_owned(),
        spritesheet_type,
        status,
        problem,
        metadata,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{create_dir_all, write};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let id = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("ccpets-{name}-{id}"))
    }

    #[test]
    fn classifies_ready_and_broken_pets() {
        let root = temp_dir("inventory");
        let ready = root.join("boba");
        let missing_sprite = root.join("broken");
        create_dir_all(&ready).unwrap();
        create_dir_all(&missing_sprite).unwrap();
        write(
            ready.join("pet.json"),
            r#"{"displayName":"Boba","kind":"cat"}"#,
        )
        .unwrap();
        write(ready.join("spritesheet.webp"), b"webp").unwrap();
        write(missing_sprite.join("pet.json"), r#"{"displayName":"Broken"}"#).unwrap();

        let pets = scan_installed_pets_in_dir(&root).unwrap();

        assert_eq!(pets.len(), 2);
        assert_eq!(pets[0].slug, "boba");
        assert_eq!(pets[0].display_name.as_deref(), Some("Boba"));
        assert_eq!(pets[0].status, PetStatus::Ready);
        assert_eq!(pets[0].spritesheet_type.as_deref(), Some("webp"));
        assert_eq!(pets[1].slug, "broken");
        assert_eq!(pets[1].status, PetStatus::Broken);
        assert_eq!(pets[1].problem.as_deref(), Some("missing spritesheet"));
    }

    #[test]
    fn returns_empty_inventory_when_root_is_missing() {
        let root = temp_dir("missing");

        let pets = scan_installed_pets_in_dir(&root).unwrap();

        assert!(pets.is_empty());
    }
}
