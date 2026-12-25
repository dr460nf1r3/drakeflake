use drakeflake_render::{UserName, render_string};
use serde_json::{Map, Value};

use crate::error::FlakeError;
use crate::expr::fill;
use crate::flake_target::SystemKind;

/// Set by `options-doc.nix` and `snapshot.nix`.
const OPTION_KEY: &str = "_drakeflakeOption";
const SUB_KEY: &str = "_drakeflakeSub";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OptionSource {
    System,
    /// A Home Manager configuration that stands on its own.
    Home,
    HomeManager(UserName),
}

impl From<SystemKind> for OptionSource {
    fn from(kind: SystemKind) -> Self {
        match kind {
            SystemKind::NixOs | SystemKind::Darwin => Self::System,
            SystemKind::Home => Self::Home,
        }
    }
}

impl OptionSource {
    pub(crate) fn options_expr(&self) -> String {
        match self {
            Self::System | Self::Home => "sys.options".to_owned(),
            Self::HomeManager(user) => format!(
                "(let u = sys.options.home-manager.users; n = {}; in if u ? valueMeta.attrs.${{n}}.configuration.options then u.valueMeta.attrs.${{n}}.configuration.options else u.type.getSubOptions [ ])",
                render_string(user.as_str())
            ),
        }
    }

    pub(crate) fn config_expr(&self) -> String {
        match self {
            Self::System | Self::Home => "sys.config".to_owned(),
            Self::HomeManager(user) => {
                format!(
                    "(sys.config.home-manager.users.${{{}}})",
                    render_string(user.as_str())
                )
            }
        }
    }

    #[must_use = "the prefix is only computed"]
    pub fn prefix(&self) -> String {
        match self {
            Self::System | Self::Home => String::new(),
            Self::HomeManager(user) => format!("home-manager.users.{}.", quote_name(user.as_str())),
        }
    }

    /// The source of nix-darwin or Home Manager, found by an option only it declares. NixOS is a part of nixpkgs.
    fn framework_roots(&self) -> String {
        let own = match self {
            Self::System => "launchd.daemons",
            Self::Home | Self::HomeManager(_) => "home.stateVersion",
        };

        format!(
            "(let decl = builtins.tryEval (toString (builtins.head (({}).{own}.declarations or [ \"\" ]))); m = if decl.success then builtins.match \"(.*/)modules/.*\" decl.value else null; in if m == null then [ ] else m)",
            self.options_expr()
        )
    }

    pub(crate) fn specialise(
        &self,
        template: &str,
        extra: &[(&str, &str)],
    ) -> Result<String, FlakeError> {
        // Outside a real user configuration, Home Manager defaults that read
        // `config` fail uncatchably. Show only their declared `defaultText`.
        let defaults = match self {
            Self::System | Self::Home => "true".to_owned(),
            Self::HomeManager(user) => format!(
                "(sys.options.home-manager.users ? valueMeta.attrs.${{{}}}.configuration.options)",
                render_string(user.as_str())
            ),
        };

        let (tree, config, roots) = (
            self.options_expr(),
            self.config_expr(),
            self.framework_roots(),
        );

        // First, so an extra value can take the place of the whole tree.
        let mut values = extra.to_vec();

        values.extend([
            ("__TREE__", tree.as_str()),
            ("__CONFIG__", config.as_str()),
            ("__DEFAULTS__", defaults.as_str()),
            ("__FRAMEWORK_ROOTS__", roots.as_str()),
        ]);

        fill(template, &values)
    }
}

fn quote_name(name: &str) -> String {
    let plain = name
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '\''))
        && name
            .chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_alphabetic() || ch == '_');

    if plain {
        name.to_owned()
    } else {
        render_string(name)
    }
}

#[must_use = "the map is consumed and only the result holds it"]
pub fn prefix_keys(map: Map<String, Value>, prefix: &str) -> String {
    if prefix.is_empty() {
        return Value::Object(map).to_string();
    }

    let renamed: Map<String, Value> = map
        .into_iter()
        .map(|(name, value)| {
            if name.starts_with(prefix) {
                (name, value)
            } else {
                (format!("{prefix}{name}"), value)
            }
        })
        .collect();

    Value::Object(renamed).to_string()
}

#[must_use = "the value is consumed and only the result holds it"]
pub fn flatten_options(value: Value) -> Map<String, Value> {
    fn visit(value: Value, out: &mut Map<String, Value>) {
        let Value::Object(mut map) = value else {
            return;
        };

        let sub = map.remove(SUB_KEY);

        if let Some(Value::String(name)) = map.remove(OPTION_KEY) {
            out.insert(name, Value::Object(map));
        } else {
            for child in map.into_values() {
                visit(child, out);
            }
        }

        if let Some(sub) = sub {
            visit(sub, out);
        }
    }

    let mut out = Map::new();
    visit(value, &mut out);
    out
}

#[cfg(test)]
mod tests;
