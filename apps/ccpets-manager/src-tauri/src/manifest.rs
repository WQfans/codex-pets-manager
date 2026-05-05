use serde::Deserialize;
use thiserror::Error;

pub const PETDEX_URL: &str = "https://petdex.crafter.run";

#[derive(Debug, Error)]
pub enum ManifestError {
    #[error("failed to fetch Petdex manifest: {0}")]
    Fetch(String),
    #[error("pet slug not found in Petdex manifest")]
    NotFound,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ManifestPet {
    pub slug: String,
    pub display_name: String,
    pub spritesheet_url: String,
    pub pet_json_url: String,
    pub zip_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct PetdexManifest {
    pub pets: Vec<ManifestPet>,
}

pub fn fetch_manifest() -> Result<PetdexManifest, ManifestError> {
    let url = format!("{PETDEX_URL}/api/manifest");
    ureq::get(&url)
        .call()
        .map_err(|err| ManifestError::Fetch(err.to_string()))?
        .into_json::<PetdexManifest>()
        .map_err(|err| ManifestError::Fetch(err.to_string()))
}

pub fn find_pet<'a>(manifest: &'a PetdexManifest, slug: &str) -> Result<&'a ManifestPet, ManifestError> {
    manifest
        .pets
        .iter()
        .find(|pet| pet.slug == slug)
        .ok_or(ManifestError::NotFound)
}

pub fn sprite_extension(url: &str) -> &'static str {
    if url.split('?').next().unwrap_or(url).ends_with(".png") {
        "png"
    } else {
        "webp"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_pet_by_slug() {
        let manifest = PetdexManifest {
            pets: vec![ManifestPet {
                slug: "boba".to_owned(),
                display_name: "Boba".to_owned(),
                spritesheet_url: "https://example.com/spritesheet.webp".to_owned(),
                pet_json_url: "https://example.com/pet.json".to_owned(),
                zip_url: None,
            }],
        };

        let pet = find_pet(&manifest, "boba").unwrap();

        assert_eq!(pet.display_name, "Boba");
    }

    #[test]
    fn resolves_sprite_extension_from_url() {
        assert_eq!(sprite_extension("https://example.com/spritesheet.png"), "png");
        assert_eq!(sprite_extension("https://example.com/spritesheet.webp?x=1"), "webp");
    }
}
