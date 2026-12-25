use core::fmt;
use std::path::Path;

use drakeflake_render::{NixValue, OptionName, render_list};
use drakeflake_state::{InputMode, ManagedOption};
use serde::Deserialize;

use super::names::SecretName;
use super::planned::{Planned, declares, sops_file};
use crate::hub::{Declared, PlacedScope, SecretFile};

/// An option with its new value. `None` takes it out of the generated file.
pub type Setting = (OptionName, Option<ManagedOption>);

/// What the dialog asks for. An empty text leaves the choice to sops-nix.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Request {
    pub file: String,
    pub user: Option<String>,
    /// More than one keeps their names. None stands for the whole file.
    pub keys: Vec<String>,
    pub name: String,
    pub owner: String,
    pub group: String,
    pub mode: String,
    pub path: String,
    pub units: Vec<String>,
}

pub struct Host<'a> {
    pub declared: &'a Declared,
    pub planned: &'a Planned,
    pub files: &'a [SecretFile],
    pub folder: Option<&'a Path>,
    /// A home on its own has the rules of a Home Manager user, but no prefix in its options.
    pub whole_system: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum DeclareError {
    Unread,
    NoModule,
    NoFile,
    Outside,
    FileName(String),
    NoKey(String),
    Name(String),
    Taken(Vec<String>),
    Unknown(String),
    Mode,
    Path,
    SystemOnly,
}

impl fmt::Display for DeclareError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unread => f.write_str("The secrets of this host are not read yet."),
            Self::NoModule => f.write_str("The sops-nix module is not loaded there."),
            Self::NoFile => f.write_str("The file is no longer in the list."),
            Self::Outside => f.write_str(
                "The file DrakeFlake writes is outside the flake, so it cannot point to a file in it.",
            ),
            Self::FileName(name) => write!(
                f,
                "{name} has characters that a path in Nix cannot hold. Rename the file."
            ),
            Self::NoKey(key) => write!(f, "The file has no key {key}."),
            Self::Name(name) => write!(f, "\"{name}\" cannot be the name of a secret."),
            Self::Taken(names) => write!(
                f,
                "There is a secret with this name already: {}. Declare the key on its own with another name.",
                names.join(", ")
            ),
            Self::Unknown(name) => write!(f, "The host has no {name}."),
            Self::Mode => f.write_str("The mode must be three or four digits from 0 to 7, such as 0440."),
            Self::Path => f.write_str("The path must start with /."),
            Self::SystemOnly => {
                f.write_str("Secrets of Home Manager have no owner, group or services to restart.")
            }
        }
    }
}

impl core::error::Error for DeclareError {}

pub fn settings(request: &Request, host: &Host<'_>) -> Result<Vec<Setting>, DeclareError> {
    let file = host
        .files
        .iter()
        .find(|file| file.path.to_str() == Some(&request.file))
        .ok_or(DeclareError::NoFile)?;

    let place = host
        .declared
        .scopes
        .iter()
        .find(|place| place.scope.user == request.user)
        .ok_or(DeclareError::NoModule)?;

    check(
        request,
        host.declared,
        request.user.is_some() || !host.whole_system,
    )?;
    let shared = shared_settings(request, file, place, host.folder)?;
    let secrets = named(request, file)?;

    let taken: Vec<String> = secrets
        .iter()
        .filter(|(secret, _)| {
            declares(&host.declared.secrets, secret) || host.planned.names.contains(secret)
        })
        .map(|(secret, _)| secret.name.clone())
        .collect();

    if !taken.is_empty() {
        return Err(DeclareError::Taken(taken));
    }

    Ok(secrets
        .iter()
        .flat_map(|(secret, key)| {
            let default = place.scope.key.as_deref().unwrap_or(&secret.name);
            let own_key = key
                .filter(|key| *key != default)
                .map(|key| text("key", key));

            let set: Vec<_> = own_key.into_iter().chain(shared.iter().cloned()).collect();

            if set.is_empty() {
                // A priority on the entry would drop what the user sets for the secret elsewhere.
                let entry = expression("submodule", "{ }".to_owned());
                return vec![(secret.entry(), Some(entry))];
            }

            set.into_iter()
                .map(|(leaf, value)| (secret.option(leaf), Some(value)))
                .collect()
        })
        .collect())
}

fn named<'a>(
    request: &'a Request,
    file: &SecretFile,
) -> Result<Vec<(SecretName, Option<&'a str>)>, DeclareError> {
    let user = request.user.as_deref();

    if !file.encrypted.format.has_keys() {
        return Ok(vec![(checked_name(user, &request.name)?, None)]);
    }

    if let Some(key) = request
        .keys
        .iter()
        .find(|key| !file.encrypted.keys.contains(key))
    {
        return Err(DeclareError::NoKey(key.clone()));
    }

    match request.keys.as_slice() {
        [] => Err(DeclareError::NoKey(String::new())),
        [key] => Ok(vec![(checked_name(user, &request.name)?, Some(key))]),
        keys => keys
            .iter()
            .map(|key| Ok((checked_name(user, key)?, Some(key.as_str()))))
            .collect(),
    }
}

/// sops-nix makes a file below `/run/secrets` from the name.
fn checked_name(user: Option<&str>, name: &str) -> Result<SecretName, DeclareError> {
    let is_file = !name.contains(char::is_control)
        && name
            .split('/')
            .all(|part| !matches!(part.trim(), "" | "." | ".."));

    is_file
        .then(|| SecretName::new(user, name))
        .ok_or_else(|| DeclareError::Name(name.to_owned()))
}

fn check(request: &Request, declared: &Declared, of_user: bool) -> Result<(), DeclareError> {
    let Request {
        owner,
        group,
        mode,
        path,
        units,
        user: _,
        file: _,
        keys: _,
        name: _,
    } = request;

    if of_user && !(owner.is_empty() && group.is_empty() && units.is_empty()) {
        return Err(DeclareError::SystemOnly);
    }

    let unknown = |name: &String, known: &[String]| !name.is_empty() && !known.contains(name);

    if unknown(owner, &declared.users) {
        return Err(DeclareError::Unknown(format!("user {owner}")));
    }

    if unknown(group, &declared.groups) {
        return Err(DeclareError::Unknown(format!("group {group}")));
    }

    if let Some(unit) = units
        .iter()
        .find(|unit| !restart_units(declared).any(|known| known == **unit))
    {
        return Err(DeclareError::Unknown(format!("service {unit}")));
    }

    let is_mode =
        matches!(mode.len(), 3 | 4) && mode.chars().all(|digit| matches!(digit, '0'..='7'));

    if !mode.is_empty() && !is_mode {
        return Err(DeclareError::Mode);
    }

    let is_absolute = path.starts_with('/') || (of_user && path.starts_with("%r/"));

    if !path.is_empty() && (!is_absolute || path.contains(char::is_control)) {
        return Err(DeclareError::Path);
    }

    Ok(())
}

/// A template such as `getty@` has no unit of its own to restart.
pub fn restart_units(declared: &Declared) -> impl Iterator<Item = String> + '_ {
    declared
        .services
        .iter()
        .filter(|name| !name.ends_with('@'))
        .map(|name| format!("{name}.service"))
}

fn shared_settings(
    request: &Request,
    file: &SecretFile,
    place: &PlacedScope,
    folder: Option<&Path>,
) -> Result<Vec<(&'static str, ManagedOption)>, DeclareError> {
    let folder = folder.ok_or(DeclareError::Outside)?;
    let mut set = Vec::new();

    if place.file.as_ref() != Some(&file.path) {
        let path = sops_file(Some(folder), &file.name)
            .ok_or_else(|| DeclareError::FileName(file.name.clone()))?;

        set.push(("sopsFile", expression("absolute path", path)));
    }

    let format = file.encrypted.format.as_str();

    if place.scope.format != format {
        set.push(text("format", format));
    }

    set.extend(
        [
            ("owner", &request.owner),
            ("group", &request.group),
            ("mode", &request.mode),
            ("path", &request.path),
        ]
        .into_iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(leaf, value)| text(leaf, value)),
    );

    if !request.units.is_empty() {
        let units: Vec<_> = request.units.iter().cloned().map(NixValue::Str).collect();

        set.push((
            "restartUnits",
            ManagedOption::typed("list of string", render_list(&units)),
        ));
    }

    Ok(set)
}

fn text(leaf: &'static str, value: &str) -> (&'static str, ManagedOption) {
    (leaf, ManagedOption::typed("string", value))
}

pub fn expression(type_name: &str, input: String) -> ManagedOption {
    ManagedOption {
        mode: InputMode::Expression,
        ..ManagedOption::typed(type_name, input)
    }
}
