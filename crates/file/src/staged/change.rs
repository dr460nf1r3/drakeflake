use core::fmt;
use core::str::FromStr;

use drakeflake_plan::ManagedOption;
use drakeflake_render::{OptionName, PackageAttr};
use serde::{Deserialize, Serialize};

/// The variant names are those of the saved files, so staged changes from before still load.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum OptionChange {
    Set(ManagedOption),
    Reset,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PackageChange {
    Add,
    Remove,
}

/// Names one row of the changes list, as `option:<name>` or `package:<attr>` in QML.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeKey {
    Option(OptionName),
    Package(PackageAttr),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownChangeKey(pub String);

impl fmt::Display for UnknownChangeKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown change key \"{}\"", self.0)
    }
}

impl core::error::Error for UnknownChangeKey {}

impl FromStr for ChangeKey {
    type Err = UnknownChangeKey;

    fn from_str(key: &str) -> Result<Self, Self::Err> {
        key.strip_prefix("option:")
            .map(|name| Self::Option(OptionName::from(name)))
            .or_else(|| {
                key.strip_prefix("package:")
                    .map(|attr| Self::Package(PackageAttr::from(attr)))
            })
            .ok_or_else(|| UnknownChangeKey(key.to_owned()))
    }
}

impl fmt::Display for ChangeKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Option(name) => write!(f, "option:{name}"),
            Self::Package(attr) => write!(f, "package:{attr}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionState {
    Set,
    Reset,
    Managed,
    Untouched,
}

impl OptionState {
    #[must_use = "only names the state"]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Set => "set",
            Self::Reset => "reset",
            Self::Managed => "managed",
            Self::Untouched => "",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackageState {
    Add,
    Remove,
    Managed,
    Untouched,
}

impl PackageState {
    #[must_use = "only names the state"]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Add => "add",
            Self::Remove => "remove",
            Self::Managed => "managed",
            Self::Untouched => "",
        }
    }
}
