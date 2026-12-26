use std::collections::BTreeMap;

use drakeflake_flake::{ArgumentFacts, GivenKind, PackageFacts};
use drakeflake_render::{NixValue, PackageAttr, render_value};
use drakeflake_state::{ArgumentName, Extra};
use serde::Serialize;
use serde_json::Value;

use crate::source::{Formal, Source};
use crate::upstream::{PresentSource, SourceRefusal, refusal};

/// Arguments that belong to nixpkgs itself. Another value is only possible as an expression.
const PLUMBING: [&str; 11] = [
    "lib",
    "stdenv",
    "stdenvNoCC",
    "pkgs",
    "config",
    "buildPackages",
    "targetPackages",
    "pkgsBuildBuild",
    "nixosTests",
    "testers",
    "darwin",
];

const SWITCH_PREFIXES: [&str; 4] = ["with", "enable", "use", "build"];
const SWITCH_SUFFIXES: [&str; 3] = ["Support", "Enabled", "Only"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Switch,
    Package,
    Text,
    Number,
    List,
    Other,
}

/// Whether the package can be changed for everything that depends on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum OverlayUse {
    Works,
    PartOfSet,
    /// The flake creates `pkgs` itself and NixOS cannot add overlays to it.
    Refused,
    /// An overlay of a home of its own would replace the ones of its flake.
    Home,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArgumentInfo {
    pub name: ArgumentName,
    pub kind: Kind,
    /// The kind only follows from the name.
    pub guessed: bool,
    pub note: String,
    /// What nixpkgs uses, as far as it can be told without building the package.
    pub current: String,
    /// `current` is the text of an expression and not its value.
    pub computed: bool,
    /// The package or set nixpkgs passes.
    pub attr: Option<PackageAttr>,
    pub sets: Vec<PackageAttr>,
    /// The package can do without it.
    pub nullable: bool,
    pub choices: Vec<String>,
    /// The packages of a switch, or the switches of a package.
    pub related: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    pub attr: PackageAttr,
    /// Name and version, as the store path has them.
    pub name: String,
    pub version: String,
    /// Where nixpkgs takes it from, when that is GitHub.
    pub present: Option<PresentSource>,
    /// Why another version cannot be built.
    pub refusal: Option<SourceRefusal>,
    /// The names of the patches nixpkgs adds.
    pub patches: Vec<String>,
    pub overlay: OverlayUse,
    /// The package this one wraps, where patches and flags belong.
    pub unwrapped: Option<PackageAttr>,
    pub extras: Vec<Extra>,
    pub tests: bool,
    pub arguments: Vec<ArgumentInfo>,
}

impl Package {
    #[must_use = "only describes the package"]
    pub fn new(attr: PackageAttr, facts: PackageFacts) -> Self {
        let sources: BTreeMap<&str, Source> = facts
            .sources
            .iter()
            .filter_map(|(file, text)| Some((file.as_str(), Source::read(text.as_deref()?))))
            .collect();

        let mut arguments: Vec<ArgumentInfo> = facts
            .arguments
            .iter()
            .filter_map(|(name, facts)| argument(name, facts, &sources))
            .collect();

        relate(&mut arguments, &sources);
        arguments.sort_by(|left, right| (left.kind, &left.name).cmp(&(right.kind, &right.name)));

        let version = facts.version.clone().unwrap_or_default();
        let present = PresentSource::of(&facts.upstream, &version);

        Self {
            refusal: refusal(&facts.upstream, present.as_ref()),
            present,
            version,
            extras: extras(&facts),
            overlay: if !facts.top {
                OverlayUse::PartOfSet
            } else if facts.source.read_only || facts.source.special {
                OverlayUse::Refused
            } else {
                OverlayUse::Works
            },
            tests: facts.attributes && facts.tests != Some(false),
            unwrapped: facts.unwrapped,
            name: facts.upstream.name.unwrap_or_default(),
            patches: facts
                .upstream
                .patches
                .into_iter()
                .flatten()
                .flatten()
                .collect(),
            arguments,
            attr,
        }
    }

    #[must_use = "only looks the argument up"]
    pub fn argument(&self, name: &str) -> Option<&ArgumentInfo> {
        self.arguments
            .iter()
            .find(|argument| argument.name.as_str() == name)
    }
}

/// `None` for a name that no Nix code can pass.
fn argument(
    name: &str,
    facts: &ArgumentFacts,
    sources: &BTreeMap<&str, Source>,
) -> Option<ArgumentInfo> {
    let source = facts
        .at
        .as_ref()
        .and_then(|(file, line, _)| Some((sources.get(file.as_str())?, *line)));

    let formal = source
        .and_then(|(source, line)| source.formal(name, line).cloned())
        .unwrap_or_default();

    let (kind, guessed) = kind(name, facts, &formal);
    let (current, computed) = current(facts, &formal);

    Some(ArgumentInfo {
        name: name.parse().ok()?,
        kind,
        guessed,
        current,
        computed,
        attr: matches!(kind, Kind::Package)
            .then(|| own_attr(name, facts))
            .flatten(),
        sets: facts.given.sets.clone(),
        nullable: formal.literal == Some(NixValue::Null)
            || facts.given.kind == Some(GivenKind::Null),
        choices: source.map_or_else(Vec::new, |(source, _)| source.choices(name).to_vec()),
        related: Vec::new(),
        note: formal.note,
    })
}

fn own_attr(name: &str, facts: &ArgumentFacts) -> Option<PackageAttr> {
    match (&facts.given.attr, facts.given.kind) {
        (Some(attr), _) => Some(attr.clone()),
        (None, Some(GivenKind::Package | GivenKind::Set)) if !facts.given.own => Some(name.into()),
        (None, _) => None,
    }
}

fn kind(name: &str, facts: &ArgumentFacts, formal: &Formal) -> (Kind, bool) {
    if PLUMBING.contains(&name) {
        return (Kind::Other, false);
    }

    match facts.given.kind {
        Some(GivenKind::Bool) => (Kind::Switch, false),
        Some(GivenKind::Package | GivenKind::Set) => (Kind::Package, false),
        Some(GivenKind::Int) => (Kind::Number, false),
        Some(GivenKind::List) => (Kind::List, false),
        Some(GivenKind::Function) => (Kind::Other, false),
        Some(GivenKind::Null | GivenKind::String | GivenKind::Unknown) | None => {
            kind_of_default(name, formal)
        }
    }
}

fn kind_of_default(name: &str, formal: &Formal) -> (Kind, bool) {
    let guess = || {
        if is_switch_name(name) {
            (Kind::Switch, true)
        } else {
            (Kind::Other, false)
        }
    };

    match &formal.literal {
        Some(NixValue::Bool(_)) => (Kind::Switch, false),
        Some(NixValue::Str(_)) => (Kind::Text, false),
        Some(NixValue::Int(_)) => (Kind::Number, false),
        Some(NixValue::List(_)) => (Kind::List, false),
        Some(NixValue::Null) if !is_switch_name(name) => (Kind::Package, true),
        Some(NixValue::Null | NixValue::Float(_) | NixValue::Attrs(_) | NixValue::Raw(_))
        | None => guess(),
    }
}

/// `withGUI`, `enableFoo` or `cudaSupport`, but not `withdrawn` or `useful`.
fn is_switch_name(name: &str) -> bool {
    SWITCH_PREFIXES.iter().any(|prefix| {
        name.strip_prefix(prefix).is_some_and(|rest| {
            rest.starts_with(|ch: char| ch.is_ascii_uppercase() || ch.is_ascii_digit())
        })
    }) || SWITCH_SUFFIXES.iter().any(|suffix| name.ends_with(suffix))
}

fn current(facts: &ArgumentFacts, formal: &Formal) -> (String, bool) {
    let given = &facts.given;

    if let Some(value) = given.value.as_ref().and_then(plain) {
        return (value, false);
    }

    match given.kind {
        Some(GivenKind::Package) => {
            let parts = [given.name.as_deref(), given.version.as_deref()];
            let text: Vec<&str> = parts
                .into_iter()
                .flatten()
                .filter(|part| !part.is_empty())
                .collect();

            (text.join(" "), false)
        }
        Some(GivenKind::Null) => ("null".to_owned(), false),
        Some(_) => (String::new(), false),
        None => match (&formal.literal, &formal.default) {
            (Some(literal), _) => (render_value(literal), false),
            (None, Some(text)) => (text.clone(), true),
            (None, None) => (String::new(), false),
        },
    }
}

fn plain(value: &Value) -> Option<String> {
    match value {
        Value::Bool(_) | Value::Number(_) => Some(value.to_string()),
        Value::String(text) => Some(render_value(&NixValue::Str(text.clone()))),
        Value::Null | Value::Array(_) | Value::Object(_) => None,
    }
}

/// A switch and what the source only uses with it.
fn relate(arguments: &mut [ArgumentInfo], sources: &BTreeMap<&str, Source>) {
    let kinds: BTreeMap<String, Kind> = arguments
        .iter()
        .map(|argument| (argument.name.to_string(), argument.kind))
        .collect();

    let mut pairs: Vec<(String, String)> = Vec::new();

    for (switch, _) in kinds.iter().filter(|(_, kind)| **kind == Kind::Switch) {
        let used = sources.values().flat_map(|source| source.used_with(switch));

        for package in used.filter(|name| kinds.get(*name) == Some(&Kind::Package)) {
            let pair = (switch.clone(), package.to_owned());

            if !pairs.contains(&pair) {
                pairs.push(pair);
            }
        }
    }

    for argument in arguments {
        let name = argument.name.as_str();

        argument.related = pairs
            .iter()
            .filter_map(|(switch, package)| {
                if switch == name {
                    Some(package.clone())
                } else {
                    (package == name).then(|| switch.clone())
                }
            })
            .collect();

        argument.nullable |= argument.kind == Kind::Package && !argument.related.is_empty();
    }
}

/// Every derivation takes these attributes, so only the build tools tell which ones are read.
fn extras(facts: &PackageFacts) -> Vec<Extra> {
    if !facts.attributes || facts.unwrapped.is_some() {
        return Vec::new();
    }

    let has = |tool: &str| {
        facts
            .tools
            .iter()
            .flatten()
            .any(|name| name.as_deref() == Some(tool))
    };

    let mut extras = Vec::new();

    if has("cmake") {
        extras.push(Extra::CmakeFlags);
    }

    if has("meson") {
        extras.push(Extra::MesonFlags);
    }

    if extras.is_empty() && facts.configures != Some(false) {
        extras.push(Extra::ConfigureFlags);
    }

    extras.extend([
        Extra::CompilerFlags,
        Extra::BuildInputs,
        Extra::NativeBuildInputs,
    ]);
    extras
}

#[cfg(test)]
mod tests;
