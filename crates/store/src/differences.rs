use std::collections::BTreeSet;

use drakeflake_render::OptionName;
use serde_json::{Map, Value};

use crate::values::ValueSnapshot;

const MARKER_PREFIX: &str = "_drakeflake";
const STORE: &str = "/nix/store/";
const HASH_LENGTH: usize = 32;

/// An option that a configuration sets in another way than an earlier one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Difference {
    pub name: OptionName,
    pub kind: DifferenceKind,
    /// Where the values differ, in the order of the attribute names.
    pub lines: Vec<DifferentPart>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DifferenceKind {
    /// Only the later configuration sets it.
    Set,
    /// Only the earlier configuration sets it.
    Unset,
    Changed,
}

/// `at` names the attribute inside the value, and is empty for the value itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DifferentPart {
    pub at: Vec<String>,
    pub before: Option<Value>,
    pub after: Option<Value>,
}

/// Options whose value is known on neither side are left out.
#[must_use = "only compares the values"]
pub fn differences(before: &ValueSnapshot, after: &ValueSnapshot) -> Vec<Difference> {
    let names: BTreeSet<&OptionName> = before
        .user_set()
        .chain(after.user_set())
        .map(|(name, _)| name)
        .collect();

    names
        .into_iter()
        .filter_map(|name| {
            let kind = match (before.is_user_set(name), after.is_user_set(name)) {
                (true, false) => DifferenceKind::Unset,
                (false, true) => DifferenceKind::Set,
                (true, true) | (false, false) => DifferenceKind::Changed,
            };

            let set = |snapshot: &ValueSnapshot| {
                snapshot
                    .value(name)
                    .filter(|_| snapshot.is_user_set(name))
                    .cloned()
            };

            let lines = match (set(before), set(after)) {
                (Some(before), Some(after)) => parts(&before, &after),
                (None, None) => Vec::new(),
                (before, after) => vec![DifferentPart {
                    at: Vec::new(),
                    before,
                    after,
                }],
            };

            (!lines.is_empty()).then(|| Difference {
                name: name.clone(),
                kind,
                lines,
            })
        })
        .collect()
}

fn parts(before: &Value, after: &Value) -> Vec<DifferentPart> {
    let mut found = Vec::new();
    compare(before, after, &mut Vec::new(), &mut found);
    found
}

fn compare(before: &Value, after: &Value, at: &mut Vec<String>, found: &mut Vec<DifferentPart>) {
    match (before, after) {
        (Value::Object(old), Value::Object(new)) if is_plain(old) && is_plain(new) => {
            let keys: BTreeSet<&String> = old.keys().chain(new.keys()).collect();

            for key in keys {
                at.push(key.clone());

                match (old.get(key), new.get(key)) {
                    (Some(old), Some(new)) => compare(old, new, at, found),
                    (old, new) => found.push(part(at, old, new)),
                }

                at.pop();
            }
        }
        (Value::Array(old), Value::Array(new)) => {
            let gone = missing_from(new, old);
            let added = missing_from(old, new);

            // The same items in another order.
            if gone.is_empty()
                && added.is_empty()
                && !old.iter().map(blank).eq(new.iter().map(blank))
            {
                found.push(part(at, Some(before), Some(after)));
            }

            found.extend(gone.into_iter().map(|item| part(at, Some(item), None)));
            found.extend(added.into_iter().map(|item| part(at, None, Some(item))));
        }
        _ if blank(before) != blank(after) => found.push(part(at, Some(before), Some(after))),
        _ => {}
    }
}

fn part(at: &[String], before: Option<&Value>, after: Option<&Value>) -> DifferentPart {
    DifferentPart {
        at: at.to_vec(),
        before: before.cloned(),
        after: after.cloned(),
    }
}

/// The items of `list` that `other` has fewer of.
fn missing_from<'a>(other: &[Value], list: &'a [Value]) -> Vec<&'a Value> {
    let mut left: Vec<Value> = other.iter().map(blank).collect();

    list.iter()
        .filter(|item| {
            let wanted = blank(item);
            let found = left.iter().position(|candidate| *candidate == wanted);
            found.map(|at| left.swap_remove(at)).is_none()
        })
        .collect()
}

fn is_plain(map: &Map<String, Value>) -> bool {
    !map.keys().any(|key| key.starts_with(MARKER_PREFIX))
}

/// The value without the hashes of store paths. Every commit gives the flake itself another one.
fn blank(value: &Value) -> Value {
    match value {
        Value::String(text) => Value::String(without_hashes(text)),
        Value::Array(items) => Value::Array(items.iter().map(blank).collect()),
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, inner)| (key.clone(), blank(inner)))
                .collect(),
        ),
        Value::Null | Value::Bool(_) | Value::Number(_) => value.clone(),
    }
}

fn without_hashes(text: &str) -> String {
    let mut parts = text.split(STORE);
    let mut plain = parts.next().unwrap_or_default().to_owned();

    for part in parts {
        plain.push_str(STORE);
        plain.push_str(part.get(HASH_LENGTH..).unwrap_or(part));
    }

    plain
}

#[cfg(test)]
mod tests;
