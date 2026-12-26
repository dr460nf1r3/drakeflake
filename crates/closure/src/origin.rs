/// The part of the configuration a chain starts from.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Origin {
    SystemPackages,
    HomePackages,
    UserPackages,
    Firmware,
    /// A systemd unit, by its name.
    Unit(String),
    /// Installed with `nix profile` or `nix-env`.
    Profile,
    /// Anything else the system links to.
    System,
}

impl Origin {
    /// The last part of `chain` that is known wins, since it is the closest to the package.
    pub(crate) fn of<'a>(chain: impl DoubleEndedIterator<Item = &'a str>, in_system: bool) -> Self {
        chain
            .rev()
            .find_map(|name| Self::known(name, in_system))
            .unwrap_or(if in_system {
                Self::System
            } else {
                Self::Profile
            })
    }

    pub(crate) fn known(name: &str, in_system: bool) -> Option<Self> {
        match name {
            "system-path" => Some(Self::SystemPackages),
            "home-manager-path" => Some(Self::HomePackages),
            "user-environment" if in_system => Some(Self::UserPackages),
            "firmware" => Some(Self::Firmware),
            _ => name
                .strip_prefix("unit-")
                .map(|unit| Self::Unit(unit.to_owned())),
        }
    }

    #[must_use = "only looks at the origin"]
    pub const fn is_list(&self) -> bool {
        matches!(
            self,
            Self::SystemPackages | Self::HomePackages | Self::UserPackages
        )
    }

    /// The option that lists such packages.
    #[must_use = "only names the option"]
    pub const fn option(&self) -> Option<&'static str> {
        match self {
            Self::SystemPackages => Some("environment.systemPackages"),
            Self::Firmware => Some("hardware.firmware"),
            Self::HomePackages
            | Self::UserPackages
            | Self::Unit(_)
            | Self::Profile
            | Self::System => None,
        }
    }
}

#[cfg(test)]
mod tests;
