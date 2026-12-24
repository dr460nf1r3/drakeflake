use drakeflake_flake::SystemKind;
use serde_json::{Value, json};

use super::Mode;
use super::session::Session;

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
            "apps": capabilities.kind == SystemKind::NixOs,
            "specialisations": capabilities.specialisations(),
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
            (SystemKind::Darwin, SystemKind::Darwin) => Self {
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
            (SystemKind::NixOs | SystemKind::Darwin, _) => Self {
                platform: native,
                kind,
                native: false,
                apply: &[Mode::Save],
                review: &[],
                rebuild: &[],
                generations: false,
                generation_modes: &[],
                images: false,
            },
        }
    }

    /// Any NixOS host can be edited, also where it cannot be switched.
    #[must_use = "only describes what the host allows"]
    pub const fn specialisations(self) -> bool {
        matches!(self.kind, SystemKind::NixOs)
    }

    #[must_use = "only describes what the host allows"]
    pub const fn here(kind: SystemKind) -> Self {
        Self::of(kind, SystemKind::native())
    }

    #[must_use = "only describes what the host allows"]
    pub fn selected(session: &Session) -> Self {
        Self::here(
            session
                .target()
                .map_or_else(SystemKind::native, |target| target.kind),
        )
    }
}

#[cfg(test)]
mod tests;
