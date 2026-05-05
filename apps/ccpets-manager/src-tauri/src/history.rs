use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum HistoryError {
    #[error("failed to read download history: {0}")]
    Read(String),
    #[error("failed to write download history: {0}")]
    Write(String),
    #[error("download history is invalid: {0}")]
    Parse(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum HistoryAction {
    Install,
    Reinstall,
    Uninstall,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DownloadHistoryEvent {
    pub slug: String,
    pub display_name: Option<String>,
    pub action: HistoryAction,
    pub timestamp: DateTime<Utc>,
    pub pet_dir: String,
    pub source_command: Option<String>,
    pub source_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DownloadHistory {
    pub events: Vec<DownloadHistoryEvent>,
}

pub fn read_download_history(path: &Path) -> Result<DownloadHistory, HistoryError> {
    if !path.exists() {
        return Ok(DownloadHistory::default());
    }

    let contents = fs::read_to_string(path).map_err(|err| HistoryError::Read(err.to_string()))?;
    serde_json::from_str(&contents).map_err(|err| HistoryError::Parse(err.to_string()))
}

pub fn append_history_event(
    path: &Path,
    event: DownloadHistoryEvent,
) -> Result<DownloadHistory, HistoryError> {
    let mut history = read_download_history(path)?;
    history.events.insert(0, event);

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| HistoryError::Write(err.to_string()))?;
    }

    let contents =
        serde_json::to_string_pretty(&history).map_err(|err| HistoryError::Write(err.to_string()))?;
    fs::write(path, contents).map_err(|err| HistoryError::Write(err.to_string()))?;
    Ok(history)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_file(name: &str) -> std::path::PathBuf {
        let id = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir()
            .join(format!("ccpets-{name}-{id}"))
            .join("downloads.json")
    }

    #[test]
    fn appends_and_reads_history_events() {
        let path = temp_file("history");
        let event = DownloadHistoryEvent {
            slug: "boba".to_owned(),
            display_name: Some("Boba".to_owned()),
            action: HistoryAction::Install,
            timestamp: Utc::now(),
            pet_dir: "/tmp/home/.codex/pets/boba".to_owned(),
            source_command: Some("npx petdex install boba".to_owned()),
            source_url: Some("https://petdex.crafter.run/pets/boba".to_owned()),
        };

        append_history_event(&path, event.clone()).unwrap();
        let history = read_download_history(&path).unwrap();

        assert_eq!(history.events, vec![event]);
    }

    #[test]
    fn missing_history_file_is_empty() {
        let path = temp_file("missing-history");

        let history = read_download_history(&path).unwrap();

        assert!(history.events.is_empty());
    }
}
