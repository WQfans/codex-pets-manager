use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::fs;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ClaudeError {
    #[error("failed to read Claude settings: {0}")]
    Read(String),
    #[error("failed to write Claude settings: {0}")]
    Write(String),
    #[error("Claude settings JSON is invalid: {0}")]
    Parse(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ClaudeIntegrationStatus {
    pub settings_path: String,
    pub settings_exists: bool,
    pub hooks_installed: bool,
}

const HOOK_EVENTS: &[&str] = &[
    "SessionStart",
    "UserPromptSubmit",
    "PreToolUse",
    "PostToolUse",
    "Stop",
    "Notification",
];

pub fn integration_status(settings_path: &Path) -> ClaudeIntegrationStatus {
    let settings_exists = settings_path.exists();
    let hooks_installed = settings_exists
        && read_settings(settings_path)
            .ok()
            .map(|settings| HOOK_EVENTS.iter().all(|event| has_ccpets_hook(&settings, event)))
            .unwrap_or(false);

    ClaudeIntegrationStatus {
        settings_path: settings_path.to_string_lossy().into_owned(),
        settings_exists,
        hooks_installed,
    }
}

pub fn install_hooks(settings_path: &Path, ccpets_command: &str) -> Result<ClaudeIntegrationStatus, ClaudeError> {
    let mut settings = read_settings(settings_path)?;
    for event in HOOK_EVENTS {
        add_hook(&mut settings, event, ccpets_command);
    }
    write_settings(settings_path, &settings)?;
    Ok(integration_status(settings_path))
}

fn read_settings(path: &Path) -> Result<Value, ClaudeError> {
    if !path.exists() {
        return Ok(json!({}));
    }

    let contents = fs::read_to_string(path).map_err(|err| ClaudeError::Read(err.to_string()))?;
    serde_json::from_str(&contents).map_err(|err| ClaudeError::Parse(err.to_string()))
}

fn write_settings(path: &Path, settings: &Value) -> Result<(), ClaudeError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| ClaudeError::Write(err.to_string()))?;
    }
    let contents =
        serde_json::to_string_pretty(settings).map_err(|err| ClaudeError::Write(err.to_string()))?;
    fs::write(path, contents).map_err(|err| ClaudeError::Write(err.to_string()))
}

fn add_hook(settings: &mut Value, event: &str, ccpets_command: &str) {
    ensure_object(settings);
    let root = settings.as_object_mut().unwrap();
    let hooks = root.entry("hooks").or_insert_with(|| json!({}));
    ensure_object(hooks);
    let hooks = hooks.as_object_mut().unwrap();
    let list = hooks.entry(event).or_insert_with(|| json!([]));
    if !list.is_array() {
        *list = json!([]);
    }
    let list = list.as_array_mut().unwrap();
    let command = format!("{ccpets_command} hook {event}");
    if !list.iter().any(|item| item.get("command").and_then(Value::as_str) == Some(command.as_str())) {
        list.push(json!({ "command": command }));
    }
}

fn has_ccpets_hook(settings: &Value, event: &str) -> bool {
    settings
        .get("hooks")
        .and_then(|hooks| hooks.get(event))
        .and_then(Value::as_array)
        .map(|hooks| {
            hooks.iter().any(|hook| {
                hook.get("command")
                    .and_then(Value::as_str)
                    .map(|command| command.contains("ccpets") && command.contains(event))
                    .unwrap_or(false)
            })
        })
        .unwrap_or(false)
}

fn ensure_object(value: &mut Value) {
    if !value.is_object() {
        *value = Value::Object(Map::new());
    }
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
            .join("settings.json")
    }

    #[test]
    fn installs_hooks_without_removing_existing_settings() {
        let path = temp_file("claude");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, r#"{"model":"sonnet"}"#).unwrap();

        let status = install_hooks(&path, "ccpets").unwrap();
        let settings = read_settings(&path).unwrap();

        assert!(status.hooks_installed);
        assert_eq!(settings.get("model").and_then(Value::as_str), Some("sonnet"));
        assert!(HOOK_EVENTS.iter().all(|event| has_ccpets_hook(&settings, event)));
    }
}
