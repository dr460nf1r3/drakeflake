//! A package that is built in another way than nixpkgs builds it.

mod source;

use core::fmt;
use core::str::FromStr;
use std::collections::{BTreeMap, BTreeSet};

use drakeflake_render::{PackageAttr, is_identifier};
use serde::{Deserialize, Serialize};
pub use source::{SourceChange, SourceRef, Upstream};

const MAX_PATCH_NAME: usize = 100;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CustomScope {
    #[default]
    Package,
    /// Everything that depends on the package gets the customised one.
    Overlay,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ArgumentName(String);

/// Part of the path of a generated file.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct PatchName(String);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Argument {
    Switch(bool),
    Number(i64),
    Text(String),
    Texts(Vec<String>),
    Package(PackageAttr),
    Packages(Vec<PackageAttr>),
    Nothing,
    Expression(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Patch {
    pub name: PatchName,
    pub text: String,
}

/// Lists of the derivation that take more entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Extra {
    ConfigureFlags,
    CmakeFlags,
    MesonFlags,
    CompilerFlags,
    BuildInputs,
    NativeBuildInputs,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Customisation {
    #[serde(default)]
    pub scope: CustomScope,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub arguments: BTreeMap<ArgumentName, Argument>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<SourceChange>,
    /// The names of patches of nixpkgs that are left out.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub dropped_patches: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub patches: Vec<Patch>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extras: BTreeMap<Extra, Vec<String>>,
    #[serde(default, skip_serializing_if = "core::ops::Not::not")]
    pub skip_tests: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadName {
    Argument,
    Patch,
    Extra,
}

impl Customisation {
    /// Without a change the package is the one of nixpkgs.
    #[must_use = "only checks the changes"]
    pub fn is_empty(&self) -> bool {
        self.arguments.is_empty() && !self.changes_the_build()
    }

    #[must_use = "only checks the changes"]
    pub fn changes_the_build(&self) -> bool {
        self.source.is_some()
            || !self.dropped_patches.is_empty()
            || !self.patches.is_empty()
            || !self.extras.is_empty()
            || self.skip_tests
    }
}

impl Extra {
    /// The attribute of the derivation.
    #[must_use = "only names the attribute"]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ConfigureFlags => "configureFlags",
            Self::CmakeFlags => "cmakeFlags",
            Self::MesonFlags => "mesonFlags",
            Self::CompilerFlags => "NIX_CFLAGS_COMPILE",
            Self::BuildInputs => "buildInputs",
            Self::NativeBuildInputs => "nativeBuildInputs",
        }
    }

    #[must_use = "only checks the kind"]
    pub const fn holds_packages(self) -> bool {
        matches!(self, Self::BuildInputs | Self::NativeBuildInputs)
    }
}

impl FromStr for Extra {
    type Err = BadName;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        [
            Self::ConfigureFlags,
            Self::CmakeFlags,
            Self::MesonFlags,
            Self::CompilerFlags,
            Self::BuildInputs,
            Self::NativeBuildInputs,
        ]
        .into_iter()
        .find(|extra| extra.as_str() == name)
        .ok_or(BadName::Extra)
    }
}

impl ArgumentName {
    #[must_use = "only reads the text"]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl PatchName {
    #[must_use = "only reads the text"]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for ArgumentName {
    type Error = BadName;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        if is_identifier(&name) {
            Ok(Self(name))
        } else {
            Err(BadName::Argument)
        }
    }
}

impl TryFrom<String> for PatchName {
    type Error = BadName;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        let safe = !name.is_empty()
            && name.len() <= MAX_PATCH_NAME
            && !name.starts_with(['.', '-'])
            && name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'));

        if safe {
            Ok(Self(name))
        } else {
            Err(BadName::Patch)
        }
    }
}

impl FromStr for ArgumentName {
    type Err = BadName;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        name.to_owned().try_into()
    }
}

impl FromStr for PatchName {
    type Err = BadName;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        name.to_owned().try_into()
    }
}

impl From<ArgumentName> for String {
    fn from(name: ArgumentName) -> Self {
        name.0
    }
}

impl From<PatchName> for String {
    fn from(name: PatchName) -> Self {
        name.0
    }
}

impl fmt::Display for ArgumentName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Display for PatchName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Display for BadName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Argument => "This is not the name of an argument.",
            Self::Patch => {
                "The name of a patch can only have letters, digits, dots, dashes and underscores."
            }
            Self::Extra => "This list of the package cannot be extended.",
        })
    }
}

impl core::error::Error for BadName {}

#[cfg(test)]
mod tests;
