use core::fmt;
use core::str::FromStr;

use drakeflake_render::{InvalidSpecialisation, PackageAttr, SpecialisationName, UserName};

use super::change::ChangeKey;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Owner {
    System,
    /// A user of Home Manager.
    Home(UserName),
    User(UserName),
}

/// Where a package is added: empty for the whole system, or `home:<user>`, `user:<user>` or the name
/// of a specialisation. A user inside a specialisation is `<specialisation>/home:<user>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub specialisation: Option<SpecialisationName>,
    pub owner: Owner,
}

impl Owner {
    #[must_use = "only builds the key"]
    pub fn key(&self, attr: PackageAttr) -> ChangeKey {
        match self {
            Self::System => ChangeKey::Package(attr),
            Self::Home(user) => ChangeKey::HomePackage(user.clone(), attr),
            Self::User(user) => ChangeKey::UserPackage(user.clone(), attr),
        }
    }

    #[must_use = "only reads the owner"]
    pub const fn user(&self) -> Option<&UserName> {
        match self {
            Self::System => None,
            Self::Home(user) | Self::User(user) => Some(user),
        }
    }
}

impl fmt::Display for Owner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::System => Ok(()),
            Self::Home(user) => write!(f, "home:{user}"),
            Self::User(user) => write!(f, "user:{user}"),
        }
    }
}

impl FromStr for Place {
    type Err = InvalidSpecialisation;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (kind, user) = text.split_once(':').unwrap_or((text, ""));
        let (outer, kind) = kind.rsplit_once('/').unwrap_or(("", kind));

        let (specialisation, owner) = match kind {
            "home" if !user.is_empty() => (outer, Owner::Home(user.into())),
            "user" if !user.is_empty() => (outer, Owner::User(user.into())),
            // A slash or colon left in the name is refused with the name.
            _ => (text, Owner::System),
        };

        Ok(Self {
            specialisation: if specialisation.is_empty() {
                None
            } else {
                Some(specialisation.parse()?)
            },
            owner,
        })
    }
}
