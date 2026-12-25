use drakeflake_file::{ManagedOptionExt as _, PriorityChoices, parse_mode, priority_choices};
use drakeflake_render::{HostName, InvalidSpecialisation, SpecialisationName};
use drakeflake_state::{InputMode, ManagedOption, Priority};
use drakeflake_validate::{parse_expression, parse_input};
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

fn mode_of(mode: &str) -> InputMode {
    parse_mode(mode).unwrap_or_else(|error| {
        log::warn!("{error}: taking the text for a typed value");
        InputMode::Typed
    })
}

/// Empty for a text that the option takes, otherwise the reason.
pub fn problem_of(type_name: &str, input: &str, mode: &str) -> String {
    match mode_of(mode) {
        InputMode::Typed => parse_input(&type_name.into(), input)
            .err()
            .map(|error| error.to_string()),
        InputMode::Expression => parse_expression(input).err().map(|error| error.to_string()),
    }
    .unwrap_or_default()
}

/// A single value of a specialisation always wins, so there is nothing to choose.
fn offered_priorities(
    type_name: &str,
    input: &str,
    mode: &str,
    in_specialisation: bool,
) -> PriorityChoices {
    let mut offered = priority_choices(type_name, input, mode_of(mode));

    if in_specialisation && !offered.choices.contains(&Priority::Merge) {
        offered.choices.clear();
    }

    offered
}

/// Drops a priority that `priority_choices` does not offer in a specialisation.
pub(super) fn settings_in_specialisation(option: &ManagedOption, settings: &Value) -> Value {
    let mode = settings
        .get("mode")
        .and_then(Value::as_str)
        .unwrap_or_default();

    let offered = offered_priorities(&option.type_name, &option.input, mode, true);
    let mut settings = settings.clone();

    if offered.choices.is_empty()
        && let Some(settings) = settings.as_object_mut()
    {
        settings.remove("priority");
    }

    settings
}

pub fn priority_choices_value(
    type_name: &str,
    input: &str,
    mode: &str,
    specialisation: &str,
) -> Value {
    let offered = offered_priorities(type_name, input, mode, !specialisation.is_empty());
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
