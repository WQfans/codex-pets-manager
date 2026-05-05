use std::path::{Path, PathBuf};

pub fn home_dir() -> Result<PathBuf, String> {
    dirs::home_dir().ok_or_else(|| "Unable to resolve home directory".to_owned())
}

pub fn ccpets_dir() -> Result<PathBuf, String> {
    Ok(ccpets_dir_for_home(&home_dir()?))
}

pub fn ccpets_pets_dir() -> Result<PathBuf, String> {
    Ok(ccpets_pets_dir_for_home(&home_dir()?))
}

pub fn codex_pets_dir() -> Result<PathBuf, String> {
    Ok(codex_pets_dir_for_home(&home_dir()?))
}

pub fn claude_settings_path() -> Result<PathBuf, String> {
    Ok(claude_settings_path_for_home(&home_dir()?))
}

pub fn config_path() -> Result<PathBuf, String> {
    Ok(ccpets_dir()?.join("config.json"))
}

pub fn state_path() -> Result<PathBuf, String> {
    Ok(ccpets_dir()?.join("state.json"))
}

pub fn history_path() -> Result<PathBuf, String> {
    Ok(ccpets_dir()?.join("history.json"))
}

pub fn events_path() -> Result<PathBuf, String> {
    Ok(ccpets_dir()?.join("events.jsonl"))
}

pub fn ccpets_dir_for_home(home: &Path) -> PathBuf {
    home.join(".ccpets")
}

pub fn ccpets_pets_dir_for_home(home: &Path) -> PathBuf {
    ccpets_dir_for_home(home).join("pets")
}

pub fn codex_pets_dir_for_home(home: &Path) -> PathBuf {
    home.join(".codex").join("pets")
}

pub fn claude_settings_path_for_home(home: &Path) -> PathBuf {
    home.join(".claude").join("settings.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derives_paths_from_home() {
        let home = Path::new("/tmp/example-home");

        assert_eq!(
            ccpets_dir_for_home(home),
            PathBuf::from("/tmp/example-home/.ccpets")
        );
        assert_eq!(
            ccpets_pets_dir_for_home(home),
            PathBuf::from("/tmp/example-home/.ccpets/pets")
        );
        assert_eq!(
            codex_pets_dir_for_home(home),
            PathBuf::from("/tmp/example-home/.codex/pets")
        );
        assert_eq!(
            claude_settings_path_for_home(home),
            PathBuf::from("/tmp/example-home/.claude/settings.json")
        );
    }
}
