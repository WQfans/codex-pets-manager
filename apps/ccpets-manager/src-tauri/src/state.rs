use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StateError {
    #[error("failed to read state: {0}")]
    Read(String),
    #[error("failed to write state: {0}")]
    Write(String),
    #[error("state file is invalid: {0}")]
    Parse(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CcpetsConfig {
    pub active_slug: Option<String>,
    pub overlay_visible: bool,
    pub always_on_top: bool,
    pub click_through: bool,
    pub size: u32,
    pub position: Option<OverlayPosition>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OverlayPosition {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CcpetsState {
    pub active_slug: Option<String>,
    pub mood: String,
    pub last_event: Option<String>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CcpetsEvent {
    pub event: String,
    pub mood: String,
    pub timestamp: DateTime<Utc>,
}

impl Default for CcpetsConfig {
    fn default() -> Self {
        Self {
            active_slug: None,
            overlay_visible: true,
            always_on_top: true,
            click_through: false,
            size: 160,
            position: None,
        }
    }
}

impl Default for CcpetsState {
    fn default() -> Self {
        Self {
            active_slug: None,
            mood: "idle".to_owned(),
            last_event: None,
            updated_at: Utc::now(),
        }
    }
}

pub fn read_config(path: &Path) -> Result<CcpetsConfig, StateError> {
    read_json_or_default(path)
}

pub fn write_config(path: &Path, config: &CcpetsConfig) -> Result<(), StateError> {
    write_json(path, config)
}

pub fn read_state(path: &Path) -> Result<CcpetsState, StateError> {
    read_json_or_default(path)
}

pub fn write_state(path: &Path, state: &CcpetsState) -> Result<(), StateError> {
    write_json(path, state)
}

pub fn select_active_pet(config_path: &Path, state_path: &Path, slug: &str) -> Result<(), StateError> {
    let mut config = read_config(config_path)?;
    config.active_slug = Some(slug.to_owned());
    write_config(config_path, &config)?;

    let mut state = read_state(state_path)?;
    state.active_slug = Some(slug.to_owned());
    state.updated_at = Utc::now();
    write_state(state_path, &state)
}

pub fn record_hook_event(
    state_path: &Path,
    events_path: &Path,
    event: &str,
) -> Result<CcpetsState, StateError> {
    let mut state = read_state(state_path)?;
    state.mood = map_event_to_mood(event).to_owned();
    state.last_event = Some(event.to_owned());
    state.updated_at = Utc::now();
    write_state(state_path, &state)?;
    append_event(events_path, event, &state.mood)?;
    Ok(state)
}

pub fn read_recent_events(path: &Path, limit: usize) -> Result<Vec<CcpetsEvent>, StateError> {
    if !path.exists() {
        return Ok(Vec::new());
    }

    let contents = fs::read_to_string(path).map_err(|err| StateError::Read(err.to_string()))?;
    let mut events = Vec::new();
    for line in contents.lines().rev().take(limit) {
        let event =
            serde_json::from_str::<CcpetsEvent>(line).map_err(|err| StateError::Parse(err.to_string()))?;
        events.push(event);
    }
    Ok(events)
}

pub fn map_event_to_mood(event: &str) -> &'static str {
    match event {
        "SessionStart" => "wake",
        "UserPromptSubmit" => "listening",
        "PreToolUse" => "working",
        "PostToolUse" => "happy",
        "Stop" => "idle",
        "Notification" => "alert",
        "Error" => "sad",
        _ => "idle",
    }
}

fn append_event(path: &Path, event: &str, mood: &str) -> Result<(), StateError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| StateError::Write(err.to_string()))?;
    }

    let event = CcpetsEvent {
        event: event.to_owned(),
        mood: mood.to_owned(),
        timestamp: Utc::now(),
    };
    let line = serde_json::to_string(&event).map_err(|err| StateError::Write(err.to_string()))?;
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|err| StateError::Write(err.to_string()))?;
    writeln!(file, "{line}").map_err(|err| StateError::Write(err.to_string()))
}

fn read_json_or_default<T>(path: &Path) -> Result<T, StateError>
where
    T: Default + for<'de> Deserialize<'de>,
{
    if !path.exists() {
        return Ok(T::default());
    }

    let contents = fs::read_to_string(path).map_err(|err| StateError::Read(err.to_string()))?;
    serde_json::from_str(&contents).map_err(|err| StateError::Parse(err.to_string()))
}

fn write_json<T>(path: &Path, value: &T) -> Result<(), StateError>
where
    T: Serialize,
{
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| StateError::Write(err.to_string()))?;
    }
    let contents = serde_json::to_string_pretty(value).map_err(|err| StateError::Write(err.to_string()))?;
    fs::write(path, contents).map_err(|err| StateError::Write(err.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_root(name: &str) -> std::path::PathBuf {
        let id = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("ccpets-{name}-{id}"))
    }

    #[test]
    fn maps_claude_events_to_moods() {
        assert_eq!(map_event_to_mood("SessionStart"), "wake");
        assert_eq!(map_event_to_mood("UserPromptSubmit"), "listening");
        assert_eq!(map_event_to_mood("PreToolUse"), "working");
        assert_eq!(map_event_to_mood("PostToolUse"), "happy");
        assert_eq!(map_event_to_mood("Notification"), "alert");
        assert_eq!(map_event_to_mood("unknown"), "idle");
    }

    #[test]
    fn records_hook_event_and_jsonl_entry() {
        let root = temp_root("state");
        let state_path = root.join("state.json");
        let events_path = root.join("events.jsonl");

        let state = record_hook_event(&state_path, &events_path, "PreToolUse").unwrap();
        let events = read_recent_events(&events_path, 5).unwrap();

        assert_eq!(state.mood, "working");
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].event, "PreToolUse");
        assert_eq!(events[0].mood, "working");
    }
}
