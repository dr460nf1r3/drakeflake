use core::fmt;

use drakeflake_file::{CheckNeeded, SettingName, check_key};
use drakeflake_flake::TypeCheck;
use serde_json::{Value, json};

use super::ChangeModel;
use crate::hub::CheckRequest;
use crate::hub::explain::Explained;

const UNRENDERED: &str = "The restored value cannot be read. Enter it again";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckState {
    Pending,
    Done(TypeCheck),
    Error(String),
}

/// The state belongs to this input. A newer input makes it stale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub input: String,
    pub state: CheckState,
    pub explained: Option<Box<Explained>>,
}

impl fmt::Display for CheckState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Pending => "pending",
            Self::Done(TypeCheck::Valid) => "ok",
            Self::Done(TypeCheck::Invalid(_)) => "invalid",
            Self::Done(TypeCheck::Failed(_)) | Self::Error(_) => "failed",
            Self::Done(TypeCheck::Unknown) => "unknown",
        })
    }
}

impl CheckState {
    pub fn message(&self) -> String {
        match self {
            Self::Pending => "Checking the value against the option type…".to_owned(),
            Self::Done(TypeCheck::Valid) => "Matches the option type".to_owned(),
            Self::Done(TypeCheck::Invalid(type_name)) => invalid_message(type_name),
            Self::Done(TypeCheck::Failed(message)) | Self::Error(message) => message.clone(),
            Self::Done(TypeCheck::Unknown) => {
                "The option type could not be checked. The build will validate it".to_owned()
            }
        }
    }

    pub const fn blocks(&self) -> bool {
        matches!(
            self,
            Self::Pending
                | Self::Error(_)
                | Self::Done(TypeCheck::Invalid(_) | TypeCheck::Failed(_))
        )
    }
}

impl ChangeModel {
    pub(super) fn check_of(&self, setting: &SettingName) -> Option<&CheckState> {
        self.checks.get(setting).map(|check| &check.state)
    }

    pub(super) fn count_pending(&self) -> usize {
        self.checks
            .values()
            .filter(|check| check.state == CheckState::Pending)
            .count()
    }

    pub(super) fn count_failed(&self) -> usize {
        self.checks
            .values()
            .filter(|check| check.state.blocks() && check.state != CheckState::Pending)
            .count()
    }

    pub(super) fn request_check(&mut self, setting: SettingName, needed: CheckNeeded) {
        let CheckNeeded {
            key: input,
            nix_value,
        } = needed;

        let Some(nix_value) = nix_value else {
            let state = CheckState::Error(UNRENDERED.to_owned());
            let explained = None;
            self.checks.insert(
                setting,
                Check {
                    input,
                    state,
                    explained,
                },
            );
            return;
        };

        let nix_value = self.stand_in(&setting).unwrap_or(nix_value);

        self.checks.insert(
            setting.clone(),
            Check {
                input: input.clone(),
                state: CheckState::Pending,
                explained: None,
            },
        );
        self.hub.request_check(CheckRequest {
            setting,
            input,
            nix_value,
        });
    }

    /// The first failed check that has an explanation, or `null`.
    pub(super) fn explained_check(&self) -> Value {
        self.checks
            .iter()
            .filter_map(|(setting, check)| Some((setting.to_string(), check.explained.as_ref()?)))
            .min_by(|(first, _), (second, _)| first.cmp(second))
            .map_or(Value::Null, |(_, explained)| json!(explained))
    }

    pub(super) fn on_checked(
        &mut self,
        setting: SettingName,
        input: String,
        result: Result<TypeCheck, String>,
        explained: Option<Box<Explained>>,
    ) {
        let current = self
            .changes
            .of(setting.specialisation.as_ref())
            .staged_option(&setting.option)
            .is_some_and(|option| check_key(option) == input);

        if !current {
            log::debug!("discarding stale type check of {setting}");
            return;
        }

        let state = result.map_or_else(CheckState::Error, CheckState::Done);
        log::debug!("type check of {setting}: {state}");
        self.checks.insert(
            setting,
            Check {
                input,
                state,
                explained,
            },
        );
    }
}

/// The second line is only for those who read regular expressions.
fn invalid_message(type_name: &str) -> String {
    type_name.split_once(" matching the pattern ").map_or_else(
        || format!("Not a valid {type_name}"),
        |(_, pattern)| {
            format!("This value does not have the expected form\nExpected pattern: {pattern}")
        },
    )
}
