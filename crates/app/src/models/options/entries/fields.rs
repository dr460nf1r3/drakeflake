use std::collections::HashSet;

use drakeflake_render::{OptionName, attr_separators};
use drakeflake_store::EntryField;
use drakeflake_validate::OptionType;
use serde::Serialize;
use serde_json::{Value, json};

use super::covers;
use crate::hub::entries::Entry;
use crate::models::one_line;
use crate::models::options::OptionModel;

const SUMMARY_WIDTH: usize = 160;
const USUAL_FIELDS: usize = 8;

/// Where the documentation alone gives a poor order.
const HINTS: [(&str, &[&str]); 2] = [
    (
        "users.users",
        &[
            "isNormalUser",
            "description",
            "extraGroups",
            "hashedPasswordFile",
            "shell",
            "openssh.authorizedKeys.keys",
            "packages",
            "home",
        ],
    ),
    (
        "fileSystems",
        &["device", "fsType", "options", "neededForBoot"],
    ),
];

/// NixOS refuses a file system without one, although its default is null.
const NEEDED: (&str, &str) = ("fileSystems", "device");

/// NixOS refuses a user that is neither a normal nor a system user.
const PRESET: (&str, &str) = ("users.users", "isNormalUser");

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
enum Group {
    Required,
    Set,
    Usual,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Rank {
    Hint(usize),
    SetElsewhere,
    Enable,
    Entries,
    Example,
    Rest,
}

#[derive(Serialize)]
struct Field<'a> {
    name: String,
    path: &'a str,
    group: Group,
    summary: String,
    /// The option has entries of its own.
    entries: bool,
    preset: &'static str,
    #[serde(skip)]
    rank: Rank,
}

impl OptionModel {
    pub(in crate::models::options) fn fields_of(
        &self,
        entry: &OptionName,
        staged: &Value,
    ) -> Value {
        let Some(parent) = self.index.entry_parent(entry.as_str()) else {
            return json!([]);
        };

        let staged: HashSet<&str> = staged
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();

        let mut fields: Vec<Field<'_>> = self
            .index
            .entry_fields(parent)
            .map(|field| self.field(parent, entry, &field, &staged))
            .collect();

        fields.sort_by_key(|field| (field.group, field.rank));

        let shown = fields
            .iter()
            .take_while(|field| field.group < Group::Usual)
            .count();

        for field in fields
            .iter_mut()
            .skip(shown)
            .take(USUAL_FIELDS)
            .take_while(|field| field.rank < Rank::Rest)
        {
            field.group = Group::Usual;
        }

        json!(fields)
    }

    fn field<'a>(
        &self,
        parent: &str,
        entry: &OptionName,
        field: &EntryField<'a>,
        staged: &HashSet<&str>,
    ) -> Field<'a> {
        let EntryField { option, path } = *field;
        let name = format!("{entry}.{path}");
        let list = self.entries.of(parent);
        let own = |known: &Entry| known.option == *entry;
        let others = |known: &Entry| known.option != *entry;

        let set_in = |wanted: &dyn Fn(&Entry) -> bool| {
            list.into_iter()
                .flat_map(|list| &list.entries)
                .filter(|known| wanted(known))
                .flat_map(|known| &known.definitions)
                .flat_map(|definition| &definition.paths)
                .any(|set| covers(path, set))
        };

        let needed = (parent, path) == NEEDED
            || attr_separators(path).next().is_none()
                && list.is_some_and(|list| list.required.iter().any(|missing| missing == path));

        let entries = self.index.holds_entries(option.name.as_str());

        let group = if needed {
            Group::Required
        } else if set_in(&own) || staged.contains(name.as_str()) {
            Group::Set
        } else {
            Group::Other
        };

        let documented = || {
            if set_in(&others) {
                Rank::SetElsewhere
            } else if path.starts_with("enable") {
                Rank::Enable
            } else if entries {
                Rank::Entries
            } else if option.example_text.is_some()
                && OptionType::from(option.type_name.as_str()).kind() != "raw"
            {
                Rank::Example
            } else {
                Rank::Rest
            }
        };

        Field {
            summary: one_line(&option.summary(), SUMMARY_WIDTH),
            preset: if (parent, path) == PRESET { "true" } else { "" },
            name,
            path,
            group,
            entries,
            rank: hint(parent, path).map_or_else(documented, Rank::Hint),
        }
    }
}

fn hint(parent: &str, path: &str) -> Option<usize> {
    HINTS
        .iter()
        .find(|(of, _)| *of == parent)?
        .1
        .iter()
        .position(|known| *known == path)
}
