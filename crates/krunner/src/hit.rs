//! The ID of a match says everything `Run` needs, because it can reach a process that never searched.

use core::fmt;
use core::str::FromStr;

use drakeflake_open::{BadName, OpenOption, OpenPackage, OpenRequest, Section, UnknownSection};
use thiserror::Error;

const MAX_USER_BYTES: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hit {
    Option(OpenOption),
    Home { user: String, name: OpenOption },
    Package(OpenPackage),
    Page(Section),
}

#[derive(Debug, PartialEq, Eq, Error)]
pub enum BadHit {
    #[error("not a match of DrakeFlake")]
    Kind,
    #[error("not the name of a user")]
    User,
    #[error("{0}")]
    Name(#[source] BadName),
    #[error("{0}")]
    Page(#[source] UnknownSection),
}

impl Hit {
    /// What **Copy Name** copies, `None` for a page.
    pub const fn name(&self) -> Option<&str> {
        match self {
            Self::Option(name) | Self::Home { user: _, name } => Some(name.as_str()),
            Self::Package(attr) => Some(attr.as_str()),
            Self::Page(_) => None,
        }
    }

    pub const fn icon(&self) -> &'static str {
        match self {
            Self::Option(_) => Section::Options.icon(),
            Self::Home { user: _, name: _ } => Section::Home.icon(),
            Self::Package(_) => Section::Packages.icon(),
            Self::Page(section) => section.icon(),
        }
    }
}

impl FromStr for Hit {
    type Err = BadHit;

    fn from_str(id: &str) -> Result<Self, Self::Err> {
        let (kind, rest) = id.split_once(':').ok_or(BadHit::Kind)?;

        match kind {
            "option" => rest.parse().map(Self::Option).map_err(BadHit::Name),
            "package" => rest.parse().map(Self::Package).map_err(BadHit::Name),
            "page" => rest.parse().map(Self::Page).map_err(BadHit::Page),
            "home" => {
                let (user, name) = rest.split_once(':').ok_or(BadHit::User)?;

                if user.is_empty() || user.len() > MAX_USER_BYTES || user.contains(char::is_control)
                {
                    return Err(BadHit::User);
                }

                Ok(Self::Home {
                    user: user.to_owned(),
                    name: name.parse().map_err(BadHit::Name)?,
                })
            }
            _ => Err(BadHit::Kind),
        }
    }
}

impl fmt::Display for Hit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Option(name) => write!(f, "option:{}", name.as_str()),
            Self::Home { user, name } => write!(f, "home:{user}:{}", name.as_str()),
            Self::Package(attr) => write!(f, "package:{}", attr.as_str()),
            Self::Page(section) => write!(f, "page:{}", section.as_str()),
        }
    }
}

impl From<Hit> for OpenRequest {
    fn from(hit: Hit) -> Self {
        match hit {
            Hit::Option(name) => Self {
                option: Some(name),
                ..Self::default()
            },
            Hit::Home { user, name } => Self {
                option: Some(name),
                home_user: Some(user),
                ..Self::default()
            },
            Hit::Package(attr) => Self {
                package: Some(attr),
                ..Self::default()
            },
            Hit::Page(section) => section.into(),
        }
    }
}

#[cfg(test)]
mod tests;
