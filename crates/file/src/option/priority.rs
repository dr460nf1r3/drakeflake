use std::borrow::Cow;

use drakeflake_plan::Priority;
use drakeflake_validate::ValueShape;

use super::OVERRIDE_PRIORITY;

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
    }
}

pub fn apply(priority: Priority, value: String) -> String {
    match wrapper(priority) {
        None => value,
        // `f -1` is a subtraction in Nix.
        Some(function) if value.starts_with('-') => format!("{function} ({value})"),
        Some(function) => format!("{function} {value}"),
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
