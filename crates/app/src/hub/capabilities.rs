use drakeflake_flake::SystemKind;
use serde_json::{Value, json};

use super::session::Session;
use super::{HomePlace, Mode, find_program};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capabilities {
    pub platform: SystemKind,
    pub kind: SystemKind,
    pub native: bool,
    pub apply: &'static [Mode],
    pub review: &'static [Mode],
    pub rebuild: &'static [Mode],
    pub generations: bool,
    pub generation_modes: &'static [Mode],
    pub images: bool,
}

impl From<Capabilities> for Value {
    fn from(capabilities: Capabilities) -> Self {
        let names = |modes: &[Mode]| modes.iter().map(|mode| mode.verb()).collect::<Vec<_>>();

        json!({
            "platform": capabilities.platform.as_str(),
            "default_flake": capabilities.platform.default_flake_path(),
            "native": capabilities.native,
            "apply": names(capabilities.apply),
            "review": names(capabilities.review),
            "rebuild": names(capabilities.rebuild),
            "generations": capabilities.generations,
            "generation_modes": names(capabilities.generation_modes),
            "images": capabilities.images,
            // The list of apps names Linux packages.
            "apps": capabilities.apps(),
            "specialisations": capabilities.specialisations(),
            "whole_system": capabilities.whole_system(),
        })
    }
}

impl Capabilities {
    #[must_use = "only describes what the host allows"]
    pub const fn of(kind: SystemKind, native: SystemKind) -> Self {
        match (kind, native) {
            (SystemKind::NixOs, SystemKind::NixOs) => Self {
                platform: native,
                kind,
                native: true,
                apply: &[
                    Mode::Save,
                    Mode::Build,
                    Mode::Vm,
                    Mode::Test,
                    Mode::Guard,
                    Mode::Switch,
                    Mode::Boot,
                ],
                review: &[Mode::Switch, Mode::Boot, Mode::Test],
                rebuild: &[
                    Mode::Build,
                    Mode::Vm,
                    Mode::Test,
                    Mode::Guard,
                    Mode::Switch,
                    Mode::Boot,
                ],
                generations: true,
                generation_modes: &[Mode::Switch, Mode::Test, Mode::Boot],
                images: true,
            },
            (SystemKind::Darwin, SystemKind::Darwin) | (SystemKind::Home, _) => Self {
                platform: native,
                kind,
                native: true,
                apply: &[Mode::Save, Mode::Build, Mode::Switch],
                review: &[Mode::Switch],
                rebuild: &[Mode::Build, Mode::Switch],
                generations: true,
                generation_modes: &[Mode::Switch],
                images: false,
            },
            (SystemKind::NixOs | SystemKind::Darwin, _) => Self::save_only(kind, native),
        }
    }

    const fn save_only(kind: SystemKind, native: SystemKind) -> Self {
        Self {
            platform: native,
            kind,
            native: false,
            apply: &[Mode::Save],
            review: &[],
            rebuild: &[],
            generations: false,
            generation_modes: &[],
            images: false,
        }
    }

    #[must_use = "only describes what the host allows"]
    pub const fn at(kind: SystemKind, place: HomePlace) -> Self {
        match (kind, place) {
            (SystemKind::Home, HomePlace::Elsewhere) => Self::save_only(kind, SystemKind::native()),
            (SystemKind::NixOs | SystemKind::Darwin | SystemKind::Home, _) => Self::here(kind),
        }
    }

    /// Only nh asks between the build and the switch.
    #[must_use = "only describes what the host allows"]
    pub fn with_installed_programs(self) -> Self {
        if find_program("nh").is_some() {
            return self;
        }

        Self {
            review: &[],
            ..self
        }
    }

    const fn apps(self) -> bool {
        match self.kind {
            SystemKind::NixOs => true,
            SystemKind::Darwin => false,
            SystemKind::Home => matches!(self.platform, SystemKind::NixOs),
        }
    }

    /// Any NixOS host can be edited, also where it cannot be switched.
    #[must_use = "only describes what the host allows"]
    pub const fn specialisations(self) -> bool {
        matches!(self.kind, SystemKind::NixOs)
    }

    /// A home belongs to one user of a system that something else sets up, with its Nix and overlays.
    #[must_use = "only describes what the host allows"]
    pub const fn whole_system(self) -> bool {
        matches!(self.kind, SystemKind::NixOs | SystemKind::Darwin)
    }

    #[must_use = "only describes what the host allows"]
    pub const fn here(kind: SystemKind) -> Self {
        Self::of(kind, SystemKind::native())
    }

    #[must_use = "only describes what the host allows"]
    pub fn selected(session: &Session) -> Self {
        let (kind, place) = session.read(|state| {
            let kind = state.target.as_ref().map(|target| target.kind);
            (kind.unwrap_or_else(SystemKind::native), state.home.place)
        });

        Self::at(kind, place)
    }
}

#[cfg(test)]
mod tests;
