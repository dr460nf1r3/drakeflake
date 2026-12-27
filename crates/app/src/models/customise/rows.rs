use drakeflake_customise::{ArgumentInfo, Kind};
use drakeflake_render::PackageAttr;
use drakeflake_state::{Argument, CustomScope};
use qtbridge::QModelItem;
use serde::Serialize;
use serde_json::{Value, json};

use super::CustomiseModel;
use crate::models::{one_line, replace_rows};

const VALUE_WIDTH: usize = 80;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, QModelItem)]
pub struct ArgumentRow {
    pub name: String,
    /// That of the argument, or `gone` when the package has no such argument anymore.
    pub kind: String,
    /// The kind only follows from the name.
    pub guessed: bool,
    pub note: String,
    /// What nixpkgs uses. Empty when that cannot be told.
    pub current: String,
    /// `current` is an expression.
    pub computed: bool,
    pub changed: bool,
    pub value: String,
    /// The arguments that belong to it.
    pub related: String,
}

impl CustomiseModel {
    pub(super) fn refresh(&mut self) {
        let rows = self.build_rows();
        replace_rows(self, rows);
        self.bump();
    }

    fn build_rows(&self) -> Vec<ArgumentRow> {
        let Some(loaded) = &self.loaded else {
            return Vec::new();
        };

        let gone = self
            .draft
            .arguments
            .iter()
            .filter(|(name, _)| loaded.package.argument(name.as_str()).is_none())
            .map(|(name, argument)| ArgumentRow {
                name: name.to_string(),
                changed: true,
                value: argument_text(argument),
                kind: "gone".to_owned(),
                ..ArgumentRow::default()
            });

        let known = loaded
            .package
            .arguments
            .iter()
            .filter(|argument| self.shows(argument))
            .map(|argument| self.row(argument));

        gone.chain(known).collect()
    }

    fn shows(&self, argument: &ArgumentInfo) -> bool {
        let found = self.query.is_empty()
            || argument.name.as_str().to_lowercase().contains(&self.query)
            || argument.note.to_lowercase().contains(&self.query);

        let wanted = argument.kind != Kind::Other
            || self.show_all
            || self.draft.arguments.contains_key(&argument.name);

        found && wanted
    }

    fn row(&self, argument: &ArgumentInfo) -> ArgumentRow {
        let value = self.draft.arguments.get(&argument.name);

        ArgumentRow {
            name: argument.name.to_string(),
            kind: kind_name(argument.kind).to_owned(),
            guessed: argument.guessed,
            note: argument.note.clone(),
            current: one_line(&argument.current, VALUE_WIDTH),
            computed: argument.computed,
            changed: value.is_some(),
            value: value.map(argument_text).unwrap_or_default(),
            related: argument.related.join(", "),
        }
    }

    pub(super) fn package_value(&self) -> Value {
        let Some(loaded) = &self.loaded else {
            return Value::Null;
        };

        let package = &loaded.package;
        let others = package
            .arguments
            .iter()
            .filter(|argument| argument.kind == Kind::Other)
            .count();

        json!({
            "version": package.version,
            "overlay": package.overlay,
            "unwrapped": package.unwrapped,
            "extras": package.extras.iter().map(|extra| json!({
                "name": extra.as_str(),
                "packages": extra.holds_packages(),
            })).collect::<Vec<_>>(),
            "tests": package.tests,
            "arguments": package.arguments.len(),
            "others": others,
            "upstream": self.upstream_value(loaded),
        })
    }

    pub(super) fn draft_value(&self) -> Value {
        let draft = &self.draft;
        let extras: serde_json::Map<String, Value> = draft
            .extras
            .iter()
            .map(|(extra, entries)| (extra.as_str().to_owned(), json!(entries.join("\n"))))
            .collect();

        json!({
            "everywhere": draft.scope == CustomScope::Overlay,
            "arguments": draft.arguments.len(),
            "patches": draft.patches.iter().map(|patch| json!({
                "name": patch.name,
                "lines": patch.text.lines().count(),
            })).collect::<Vec<_>>(),
            "extras": extras,
            "skipTests": draft.skip_tests,
            "source": self.source_value(),
            "dropped": draft.dropped_patches,
            "empty": draft.is_empty(),
            "customised": !self.staged.is_empty(),
        })
    }

    /// `Null` for an argument the package does not have.
    pub(super) fn argument_value(&self, name: &str) -> Value {
        let Some((loaded, argument)) = self
            .loaded
            .as_ref()
            .and_then(|loaded| Some((loaded, loaded.package.argument(name)?)))
        else {
            return Value::Null;
        };

        let mut value = json!(self.row(argument));

        if let Some(fields) = value.as_object_mut() {
            fields.extend([
                ("current".to_owned(), json!(argument.current)),
                ("nullable".to_owned(), json!(argument.nullable)),
                ("choices".to_owned(), json!(argument.choices)),
                (
                    "suggestions".to_owned(),
                    json!(loaded.suggestions.get(&argument.name)),
                ),
                (
                    "draft".to_owned(),
                    json!(self.draft.arguments.get(&argument.name)),
                ),
            ]);
        }

        value
    }

    #[cfg(test)]
    pub(super) fn names(&self) -> Vec<&str> {
        self.rows.iter().map(|row| row.name.as_str()).collect()
    }
}

/// The same names as [`Kind`] has in JSON.
const fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Switch => "switch",
        Kind::Package => "package",
        Kind::Text => "text",
        Kind::Number => "number",
        Kind::List => "list",
        Kind::Other => "other",
    }
}

pub fn argument_text(argument: &Argument) -> String {
    let attrs = |attrs: &[PackageAttr]| {
        attrs
            .iter()
            .map(PackageAttr::as_str)
            .collect::<Vec<_>>()
            .join(", ")
    };

    let text = match argument {
        Argument::Switch(on) => on.to_string(),
        Argument::Number(number) => number.to_string(),
        Argument::Text(text) | Argument::Expression(text) => text.clone(),
        Argument::Texts(texts) => texts.join(", "),
        Argument::Package(attr) => attr.to_string(),
        Argument::Packages(list) => attrs(list),
        Argument::Nothing => "null".to_owned(),
    };

    one_line(&text, VALUE_WIDTH)
}
