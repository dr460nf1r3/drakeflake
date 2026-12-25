use std::collections::BTreeSet;

use drakeflake_flake::SystemKind;
use drakeflake_open::Section;
use drakeflake_render::OptionName;
use drakeflake_validate::OptionType;
use serde::Serialize;
use serde_json::{Value, json};

use super::OptionModel;
use super::details::ValueDetails;
use crate::models::count_i32;

const NIX: &str = "nix.enable";
const MANUAL: &str = "documentation.nixos.enable";
const NH: &str = "programs.nh.enable";
const NH_CLEAN: &str = "programs.nh.clean.enable";
const NH_CLEAN_USER: &str = "programs.nh.clean.user";
const PRIMARY_USER: &str = "system.primaryUser";
const COLLECT: &str = "nix.gc.automatic";
const OPTIMISE: &str = "nix.optimise.automatic";
const AUTO_OPTIMISE: &str = "nix.settings.auto-optimise-store";
const FIRMWARE: &str = "hardware.enableRedistributableFirmware";
const ALL_FIRMWARE: &str = "hardware.enableAllFirmware";
const AMD_MICROCODE: &str = "hardware.cpu.amd.updateMicrocode";
const INTEL_MICROCODE: &str = "hardware.cpu.intel.updateMicrocode";

const EXAMPLES: usize = 5;

const CAN_CLEAN: When = When::Values(&[(NH, Is::On), (COLLECT, Is::Off), (NH_CLEAN, Is::Off)]);

/// In the order of the Actions page. `recommendations.js` has the texts of each key.
const RECOMMENDATIONS: &[Recommendation] = &[
    // Broken docs slow the option index down, with and without the manual.
    Recommendation {
        key: "fix-docs",
        on: |_| true,
        when: When::BrokenDocs,
        then: Then::ShowBrokenDocs,
    },
    Recommendation {
        key: "manual",
        on: |_| true,
        when: When::Values(&[(MANUAL, Is::Off)]),
        then: Then::TurnOn(MANUAL),
    },
    Recommendation {
        key: "nh",
        on: |_| true,
        when: When::Values(&[(NH, Is::Off)]),
        then: Then::TurnOn(NH),
    },
    // nix-darwin refuses auto-optimise-store ("known to corrupt the Nix Store").
    Recommendation {
        key: "optimise-schedule",
        on: |place| place.kind == SystemKind::Darwin,
        when: When::Values(&[(NIX, Is::NotOff), (OPTIMISE, Is::Off)]),
        then: Then::TurnOn(OPTIMISE),
    },
    Recommendation {
        key: "optimise",
        on: |place| place.kind != SystemKind::Darwin,
        when: When::Values(&[(AUTO_OPTIMISE, Is::Off)]),
        then: Then::TurnOn(AUTO_OPTIMISE),
    },
    Recommendation {
        key: "clean",
        on: |place| place.kind != SystemKind::Darwin,
        when: CAN_CLEAN,
        then: Then::TurnOn(NH_CLEAN),
    },
    // nix-darwin refuses to activate with the cleaner enabled but no user set for it.
    Recommendation {
        key: "clean",
        on: |place| place.kind == SystemKind::Darwin,
        when: CAN_CLEAN,
        then: Then::TurnOnFor {
            option: NH_CLEAN,
            user: NH_CLEAN_USER,
            from: PRIMARY_USER,
        },
    },
    Recommendation {
        key: "gc",
        on: |_| true,
        when: When::Values(&[(NIX, Is::NotOff), (NH, Is::Undeclared), (COLLECT, Is::Off)]),
        then: Then::TurnOn(COLLECT),
    },
    Recommendation {
        key: "firmware",
        on: |place| !place.cpu.is_empty(),
        when: When::Values(&[(FIRMWARE, Is::Off), (ALL_FIRMWARE, Is::Off)]),
        then: Then::TurnOn(FIRMWARE),
    },
    Recommendation {
        key: "microcode",
        on: |place| place.cpu == "amd",
        when: When::Values(&[(AMD_MICROCODE, Is::Off)]),
        then: Then::TurnOn(AMD_MICROCODE),
    },
    Recommendation {
        key: "microcode",
        on: |place| place.cpu == "intel",
        when: When::Values(&[(INTEL_MICROCODE, Is::Off)]),
        then: Then::TurnOn(INTEL_MICROCODE),
    },
    Recommendation {
        key: "generations",
        on: |place| place.kind != SystemKind::Home,
        when: When::MoreGenerationsThan(20),
        then: Then::Open(Section::Cleanup),
    },
    Recommendation {
        key: "home-generations",
        on: |place| place.kind == SystemKind::Home,
        when: When::MoreGenerationsThan(20),
        then: Then::Open(Section::Cleanup),
    },
    Recommendation {
        key: "inputs",
        on: |_| true,
        when: When::NixpkgsDaysOver(30),
        then: Then::Open(Section::Inputs),
    },
];

struct Recommendation {
    key: &'static str,
    on: fn(Place<'_>) -> bool,
    when: When,
    then: Then,
}

#[derive(Clone, Copy)]
pub(super) struct Place<'a> {
    kind: SystemKind,
    /// Empty for a system of another computer.
    cpu: &'a str,
}

enum When {
    Values(&'static [(&'static str, Is)]),
    BrokenDocs,
    MoreGenerationsThan(i32),
    NixpkgsDaysOver(i32),
}

#[derive(Clone, Copy)]
enum Is {
    On,
    Off,
    /// Also while the value is unknown, and without such an option.
    NotOff,
    Undeclared,
}

/// An option that is managed or staged here is never turned on.
enum Then {
    TurnOn(&'static str),
    /// Also sets the option `user` to the value of `from`, if only that one is set.
    TurnOnFor {
        option: &'static str,
        user: &'static str,
        from: &'static str,
    },
    ShowBrokenDocs,
    Open(Section),
}

#[derive(Serialize)]
struct Shown<'a> {
    key: &'static str,
    /// Generations, days, or options with broken docs.
    count: i32,
    #[serde(flatten)]
    action: Action<'a>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Action<'a> {
    Stage {
        option: &'static str,
        input: &'static str,
        also: Option<Extra>,
    },
    Search {
        search: &'a str,
        examples: &'a [&'a str],
    },
    Open {
        section: Section,
    },
}

#[derive(Serialize)]
struct Extra {
    option: &'static str,
    #[serde(rename = "type")]
    type_name: String,
    input: String,
}

impl OptionModel {
    pub(super) fn place<'a>(&self, cpu: &'a str) -> Place<'a> {
        Place {
            kind: self.hub.capabilities().kind,
            cpu,
        }
    }

    pub(super) fn recommended(
        &self,
        place: Place<'_>,
        generations: i32,
        nixpkgs_days: i32,
        touched: &[String],
    ) -> Value {
        let broken = self.broken_docs();

        let shown = RECOMMENDATIONS
            .iter()
            .filter(|it| (it.on)(place))
            .filter_map(|it| {
                let (holds, count) = match it.when {
                    When::Values(values) => (
                        values.iter().all(|(option, is)| self.finds(option, *is)),
                        count_i32(broken.len()),
                    ),
                    When::BrokenDocs => (!broken.is_empty(), count_i32(broken.len())),
                    When::MoreGenerationsThan(limit) => (generations > limit, generations),
                    When::NixpkgsDaysOver(limit) => (nixpkgs_days > limit, nixpkgs_days),
                };

                Some(Shown {
                    key: it.key,
                    count,
                    action: holds
                        .then(|| self.action(&it.then, &broken, touched))
                        .flatten()?,
                })
            });

        json!(shown.collect::<Vec<_>>())
    }

    fn action<'a>(
        &self,
        then: &Then,
        broken: &'a [&'a str],
        touched: &[String],
    ) -> Option<Action<'a>> {
        let free = |option: &str| !touched.iter().any(|name| name == option);
        let turn_on = |option, also| {
            free(option).then_some(Action::Stage {
                option,
                input: "true",
                also,
            })
        };

        match *then {
            Then::TurnOn(option) => turn_on(option, None),
            Then::TurnOnFor { option, user, from } => turn_on(
                option,
                free(user).then(|| self.user_for(user, from)).flatten(),
            ),
            Then::ShowBrokenDocs => Some(Action::Search {
                search: broken.first()?,
                examples: broken.get(..EXAMPLES).unwrap_or(broken),
            }),
            Then::Open(section) => Some(Action::Open { section }),
        }
    }

    fn user_for(&self, option: &'static str, from: &str) -> Option<Extra> {
        let (_, known) = self.setting(from)?;
        let input = known.input.filter(|name| !name.is_empty())?;
        let (type_name, current) = self.setting(option)?;
        let unset = current.input.is_none_or(|text| text == "null");

        (unset && !type_name.is_empty()).then_some(Extra {
            option,
            type_name,
            input,
        })
    }

    fn finds(&self, option: &str, is: Is) -> bool {
        let shown = self.setting(option).map(|(_, value)| value.display);

        match is {
            Is::On => shown.as_deref() == Some("true"),
            Is::Off => shown.as_deref() == Some("false"),
            Is::NotOff => shown.as_deref() != Some("false"),
            Is::Undeclared => shown.is_none(),
        }
    }

    fn setting(&self, option: &str) -> Option<(String, ValueDetails)> {
        let name = OptionName::from(option);
        let type_name = self.declaration(&name)?.type_name.clone();
        let value = self.value_details(&name, &OptionType::from(type_name.as_str()));

        Some((type_name, value))
    }

    fn broken_docs(&self) -> Vec<&str> {
        self.index
            .search("", |info| {
                info.description == drakeflake_flake::UNDOCUMENTED
            })
            .into_iter()
            .filter_map(|position| self.index.entry(position))
            .map(|info| info.name.as_str())
            .collect()
    }
}

pub(super) fn options_read(place: Place<'_>) -> BTreeSet<&'static str> {
    let mut read = BTreeSet::new();

    for recommendation in RECOMMENDATIONS.iter().filter(|it| (it.on)(place)) {
        if let When::Values(values) = recommendation.when {
            read.extend(values.iter().map(|(option, _)| option));
        }

        match recommendation.then {
            Then::TurnOn(option) => read.extend([option]),
            Then::TurnOnFor { option, user, from } => read.extend([option, user, from]),
            Then::ShowBrokenDocs | Then::Open(_) => {}
        }
    }

    read
}

#[cfg(test)]
pub mod tests;
