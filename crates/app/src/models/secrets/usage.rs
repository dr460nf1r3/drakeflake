use core::fmt;

use drakeflake_render::{OptionName, split_option_name};
use drakeflake_state::{ManagedOption, ManagedState};

use super::declare::{Setting, expression};
use super::names::{SecretName, path_expression};
use super::planned::is_named;
use crate::hub::PlacedSecret;

const PASSWORD: &str = "hashedPasswordFile";

/// Options that take the path of a file with a secret in it.
const FILE_OPTIONS: [&str; 5] = [
    PASSWORD,
    "passwordFile",
    "environmentFile",
    "tokenFile",
    "credentialsFile",
];

#[derive(Debug, PartialEq, Eq)]
pub enum UseError {
    NoSecret(String),
    NoFileOption(OptionName),
    Owned(String),
    UsedBy(OptionName),
}

impl fmt::Display for UseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSecret(name) => write!(f, "The system has no secret {name}."),
            Self::NoFileOption(option) => write!(f, "{option} takes no file with a secret."),
            Self::Owned(name) => write!(
                f,
                "The password of a user needs a secret that belongs to root. Remove the owner and the group of {name} from your configuration first."
            ),
            Self::UsedBy(option) => {
                write!(f, "{option} uses this secret. Change that option first.")
            }
        }
    }
}

impl core::error::Error for UseError {}

pub fn takes_secret(option: &str) -> bool {
    let parts = split_option_name(option);

    parts.first().is_some_and(|first| first != "home-manager")
        && parts
            .last()
            .is_some_and(|leaf| FILE_OPTIONS.contains(&leaf.as_str()))
}

fn is_password(option: &str) -> bool {
    matches!(split_option_name(option).as_slice(), [first, users, _, leaf]
        if first == "users" && users == "users" && leaf == PASSWORD)
}

/// The settings with which `option` reads the system secret `name`.
pub fn use_in<'a>(
    name: &str,
    option: &OptionName,
    type_name: &str,
    plan: &ManagedState,
    mut secrets: impl Iterator<Item = &'a PlacedSecret>,
) -> Result<Vec<Setting>, UseError> {
    let secret = SecretName::new(None, name);

    let placed = secrets
        .find(|placed| is_named(placed, &secret))
        .ok_or_else(|| UseError::NoSecret(name.to_owned()))?;

    if !takes_secret(option.as_str()) {
        return Err(UseError::NoFileOption(option.clone()));
    }

    let mut settings = vec![(
        option.clone(),
        Some(expression(type_name, path_expression(name))),
    )];

    if is_password(option.as_str()) {
        let owned = [
            ("owner", &placed.secret.owner),
            ("group", &placed.secret.group),
        ]
        .into_iter()
        .any(|(leaf, holder)| {
            !matches!(holder.as_str(), "" | "root")
                && !plan.options.contains_key(&secret.option(leaf))
        });

        if owned {
            return Err(UseError::Owned(name.to_owned()));
        }

        // Users are made before other secrets are placed, and sops-nix refuses an owner there.
        settings.push((
            secret.option("neededForUsers"),
            Some(ManagedOption::typed("boolean", "true")),
        ));
        settings.extend(["owner", "group", "mode"].map(|leaf| (secret.option(leaf), None)));
    }

    Ok(settings)
}

pub fn remove(secret: &SecretName, plan: &ManagedState) -> Result<Vec<Setting>, UseError> {
    let path = split_option_name(&format!("config.{}.path", secret.entry()));
    let reader = core::iter::once(plan)
        .chain(plan.specialisations.values())
        .flat_map(|state| &state.options)
        .find(|(_, value)| split_option_name(value.input.trim()) == path);

    if let Some((option, _)) = reader {
        return Err(UseError::UsedBy(option.clone()));
    }

    Ok(plan
        .options
        .keys()
        .filter(|option| SecretName::of(option).is_some_and(|(owner, _)| owner == *secret))
        .map(|option| (option.clone(), None))
        .collect())
}
