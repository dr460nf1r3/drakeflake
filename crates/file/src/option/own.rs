use drakeflake_state::{ManagedOption, Priority};

use super::managed::ManagedOptionExt as _;
use super::priority::{apply, wrap};
use crate::error::FileError;
use crate::module::host_condition;

/// The value as a person writes it in a file of their own, so it does not win over the other settings.
pub fn own_value(option: &ManagedOption, name: &str) -> Result<String, FileError> {
    option.check_settings(name)?;

    let priority = match option.effective_priority() {
        Priority::Override => Priority::Normal,
        kept @ (Priority::Default
        | Priority::Normal
        | Priority::Force
        | Priority::Merge
        | Priority::Before
        | Priority::After
        | Priority::Replace) => kept,
    };

    let value = apply(priority, option.value()?.text);

    Ok(match &option.host {
        Some(host) => wrap(
            &format!("lib.mkIf ({})", host_condition(host.as_str())),
            &value,
        ),
        None => value,
    })
}
