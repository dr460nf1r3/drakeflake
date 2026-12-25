use std::borrow::Cow;

use drakeflake_state::Priority;
use drakeflake_validate::ValueShape;

use super::OVERRIDE_PRIORITY;

/// Below `lib.mkForce` (50), because a specialisation inherits every definition of the configuration.
const SPECIALISATION_PRIORITY: u32 = 40;

pub const fn choices(shape: ValueShape) -> &'static [Priority] {
    match shape {
        ValueShape::Scalar => &[
            Priority::Override,
            Priority::Default,
            Priority::Normal,
            Priority::Force,
        ],
        ValueShape::List => &[
            Priority::Merge,
            Priority::Before,
            Priority::After,
            Priority::Replace,
        ],
        ValueShape::Attrs => &[Priority::Merge, Priority::Replace],
        ValueShape::PackageConfig => &[Priority::Merge],
    }
}

pub fn apply(priority: Priority, value: String) -> String {
    match wrapper(priority) {
        None => value,
        Some(function) => wrap(&function, &value),
    }
}

/// `base` is the priority of the inherited definition of the same option.
pub fn apply_over(priority: Priority, base: Option<Priority>, value: String) -> String {
    let win = format!("lib.mkOverride {SPECIALISATION_PRIORITY}");

    match priority {
        Priority::Default
        | Priority::Normal
        | Priority::Override
        | Priority::Force
        | Priority::Replace => wrap(&win, &value),
        Priority::Merge | Priority::Before | Priority::After => {
            let ordered = apply(priority, value);

            match base {
                // Only definitions of the same priority merge.
                Some(Priority::Replace) => wrap("lib.mkForce", &ordered),
                Some(Priority::Override | Priority::Force) => wrap(&win, &ordered),
                Some(
                    Priority::Default
                    | Priority::Normal
                    | Priority::Merge
                    | Priority::Before
                    | Priority::After,
                )
                | None => ordered,
            }
        }
    }
}

pub fn wrap(function: &str, value: &str) -> String {
    // `f -1` is a subtraction in Nix, and `f g x` calls `f` with two arguments.
    if value.starts_with('-') || value.starts_with("lib.") {
        format!("{function} ({value})")
    } else {
        format!("{function} {value}")
    }
}

fn wrapper(priority: Priority) -> Option<Cow<'static, str>> {
    match priority {
        Priority::Normal | Priority::Merge => None,
        Priority::Default => Some(Cow::Borrowed("lib.mkDefault")),
        Priority::Override => Some(Cow::Owned(format!("lib.mkOverride {OVERRIDE_PRIORITY}"))),
        Priority::Force | Priority::Replace => Some(Cow::Borrowed("lib.mkForce")),
        Priority::Before => Some(Cow::Borrowed("lib.mkBefore")),
        Priority::After => Some(Cow::Borrowed("lib.mkAfter")),
    }
}
