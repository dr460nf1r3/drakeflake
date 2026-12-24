use core::fmt;
use core::str::FromStr;

use drakeflake_plan::{ManagedOption, ModulePath, Origin, PinnedPackage};
use drakeflake_render::{OptionName, PackageAttr, SpecialisationName};
use serde::{Deserialize, Serialize};

/// The variant names are those of the saved files, so staged changes from before still load.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum OptionChange {
    Set(ManagedOption),
    Reset,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PackageChange {
    Add,
    Remove,
    /// From another source than the nixpkgs of the system.
    Take(PinnedPackage),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModuleChange {
    Add,
    Remove,
}

/// Names one row of the changes list, as `option:<name>`, `package:<attr>`, `module:<path>`,
/// `source:<origin>` or `specialisation:<name>:` in front of an option or package in QML.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeKey {
    Option(OptionName),
    Package(PackageAttr),
    Module(ModulePath),
    Source(Origin),
    In(SpecialisationName, Box<Self>),
}

/// The same option can be set in the configuration and in each specialisation.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SettingName {
    pub specialisation: Option<SpecialisationName>,
    pub option: OptionName,
}

impl From<OptionName> for SettingName {
    fn from(option: OptionName) -> Self {
        Self {
            specialisation: None,
            option,
        }
    }
}

impl fmt::Display for SettingName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.specialisation {
            Some(name) => f.write_str(&name.option_path(self.option.as_str())),
            None => self.option.fmt(f),
        }
    }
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
        let unknown = || UnknownChangeKey(key.to_owned());

        match key.split_once(':') {
            Some(("option", name)) => Ok(Self::Option(name.into())),
            Some(("package", attr)) => Ok(Self::Package(attr.into())),
            Some(("module", path)) => path.parse().map(Self::Module).map_err(|_invalid| unknown()),
            Some(("source", origin)) => origin
                .parse()
                .map(Self::Source)
                .map_err(|_invalid| unknown()),
            Some(("specialisation", inner)) => {
                let (name, inner) = inner.split_once(':').ok_or_else(unknown)?;
                let name = name.parse().map_err(|_invalid| unknown())?;

                Ok(Self::In(name, Box::new(inner.parse()?)))
            }
            Some(_) | None => Err(unknown()),
        }
    }
}

impl fmt::Display for ChangeKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Option(name) => write!(f, "option:{name}"),
            Self::Package(attr) => write!(f, "package:{attr}"),
            Self::Module(path) => write!(f, "module:{path}"),
            Self::Source(origin) => write!(f, "source:{origin}"),
            Self::In(name, inner) => write!(f, "specialisation:{name}:{inner}"),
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
