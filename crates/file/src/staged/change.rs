use core::fmt;
use core::str::FromStr;

use drakeflake_render::{OptionName, PackageAttr, SpecialisationName, UserName};
use drakeflake_state::{
    Customisation, FlakeModule, ManagedOption, ModulePath, Origin, PinnedPackage,
};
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

/// Of a module, a package of a user, or an exception in `nixpkgs.config`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntryChange {
    Add,
    Remove,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CustomChange {
    Set(Box<Customisation>),
    /// Back to the package as nixpkgs builds it.
    Remove,
}

/// Names one row of the changes list in QML.
///
/// As `option:<name>`, `package:<attr>`, `module:<path>`, `source:<origin>`, `custom:<attr>`,
/// `flake-module:<input>:<kind>:<name>`, `home-package:<user>:<attr>`,
/// `user-package:<user>:<attr>`, `allow:<name>` or `specialisation:<name>:` in front of one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeKey {
    Option(OptionName),
    Package(PackageAttr),
    Module(ModulePath),
    Source(Origin),
    HomePackage(UserName, PackageAttr),
    UserPackage(UserName, PackageAttr),
    /// An unfree or insecure package that nixpkgs may build.
    Allow(String),
    Custom(PackageAttr),
    FlakeModule(FlakeModule),
    In(SpecialisationName, Box<Self>),
}

impl ChangeKey {
    #[must_use = "only builds the key"]
    pub fn within(self, scope: Option<&SpecialisationName>) -> Self {
        match scope {
            Some(name) => Self::In(name.clone(), Box::new(self)),
            None => self,
        }
    }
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
            Some(("custom", attr)) => Ok(Self::Custom(attr.into())),
            Some(("module", path)) => path.parse().map(Self::Module).map_err(|_invalid| unknown()),
            Some(("source", origin)) => origin
                .parse()
                .map(Self::Source)
                .map_err(|_invalid| unknown()),
            Some(("home-package", entry)) => entry
                .split_once(':')
                .map(|(user, attr)| Self::HomePackage(user.into(), attr.into()))
                .ok_or_else(unknown),
            Some(("user-package", entry)) => entry
                .split_once(':')
                .map(|(user, attr)| Self::UserPackage(user.into(), attr.into()))
                .ok_or_else(unknown),
            Some(("allow", name)) => Ok(Self::Allow(name.to_owned())),
            Some(("flake-module", module)) => module
                .parse()
                .map(Self::FlakeModule)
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
            Self::HomePackage(user, attr) => write!(f, "home-package:{user}:{attr}"),
            Self::UserPackage(user, attr) => write!(f, "user-package:{user}:{attr}"),
            Self::Allow(name) => write!(f, "allow:{name}"),
            Self::Custom(attr) => write!(f, "custom:{attr}"),
            Self::FlakeModule(module) => write!(f, "flake-module:{module}"),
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
