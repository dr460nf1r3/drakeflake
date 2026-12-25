use drakeflake_file::{ManagedOptionExt as _, parse_mode, priority_choices};
use drakeflake_render::{HostName, InvalidSpecialisation, SpecialisationName};
use drakeflake_state::{InputMode, ManagedOption};
use serde_json::{Value, json};

/// QML sends an empty name for the configuration itself.
pub fn specialisation(name: &str) -> Result<Option<SpecialisationName>, InvalidSpecialisation> {
    if name.is_empty() {
        Ok(None)
    } else {
        name.parse().map(Some)
    }
}

pub fn settings_value(option: &ManagedOption) -> Value {
    json!({
        "mode": option.mode.to_string(),
        "priority": option.priority.map(|priority| priority.to_string()).unwrap_or_default(),
        "effectivePriority": option.effective_priority().to_string(),
        "host": option.host.as_ref().map_or("", HostName::as_str),
    })
}

pub fn priority_choices_value(type_name: &str, input: &str, mode: &str) -> Value {
    let mode = parse_mode(mode).unwrap_or_else(|error| {
        log::warn!("{error}: offering the priorities of a typed value");
        InputMode::Typed
    });

    let offered = priority_choices(type_name, input, mode);
    let choices: Vec<String> = offered
        .choices
        .into_iter()
        .map(|priority| priority.to_string())
        .collect();

    json!({ "choices": choices, "implicit": offered.implicit.to_string() })
}

/// Version 1.1 had no text field for the types of `/etc/passwd` and kept the quotes of the user.
pub(super) fn editor_text(option: &ManagedOption) -> String {
    option
        .type_name
        .strip_suffix(", not containing newlines or colons")
        .and_then(|_| option.input.strip_prefix('"')?.strip_suffix('"'))
        .filter(|text| !text.contains(['"', '\\', '$']))
        .unwrap_or(&option.input)
        .to_owned()
}
