use std::collections::BTreeSet;

use drakeflake_hardware::Sign;
use drakeflake_render::OptionName;
use drakeflake_state::InputMode;
use serde::Serialize;
use serde_json::{Value, json};

use super::{Is, OptionModel};
use crate::models::value_state::ValueState;

const FIRMWARE: &str = "hardware.enableRedistributableFirmware";
const ALL_FIRMWARE: &str = "hardware.enableAllFirmware";
const AMD_MICROCODE: &str = "hardware.cpu.amd.updateMicrocode";
const INTEL_MICROCODE: &str = "hardware.cpu.intel.updateMicrocode";
const GRAPHICS: &str = "hardware.graphics.enable";
const LOGIN_SCREEN: &str = "services.displayManager.enable";
const VIDEO_DRIVERS: &str = "services.xserver.videoDrivers";
const BLUETOOTH: &str = "hardware.bluetooth.enable";
const FPRINTD: &str = "services.fprintd.enable";
const POWER_PROFILES: &str = "services.power-profiles-daemon.enable";
const TLP: &str = "services.tlp.enable";
const AUTO_CPUFREQ: &str = "services.auto-cpufreq.enable";
const TUNED: &str = "services.tuned.enable";
const FSTRIM: &str = "services.fstrim.enable";
const FWUPD: &str = "services.fwupd.enable";
const LIBVIRTD: &str = "virtualisation.libvirtd.enable";
const KERNEL_MODULES: &str = "boot.kernelModules";

/// In the order of the page. `hardware.js` has the texts of each key.
const CHECKS: &[Check] = &[
    Check {
        key: "microcode",
        sign: Sign::Amd,
        needs: &[],
        gap: &[(AMD_MICROCODE, Is::Off)],
        then: Then::turn_on(AMD_MICROCODE),
    },
    Check {
        key: "microcode",
        sign: Sign::Intel,
        needs: &[],
        gap: &[(INTEL_MICROCODE, Is::Off)],
        then: Then::turn_on(INTEL_MICROCODE),
    },
    Check {
        key: "firmware",
        sign: Sign::Real,
        needs: &[],
        gap: &[(FIRMWARE, Is::Off), (ALL_FIRMWARE, Is::NotOn)],
        then: Then::turn_on(FIRMWARE),
    },
    Check {
        key: "graphics",
        sign: Sign::Graphics,
        needs: &[(LOGIN_SCREEN, Is::On)],
        gap: &[(GRAPHICS, Is::Off)],
        then: Then::turn_on(GRAPHICS),
    },
    Check {
        key: "nvidia",
        sign: Sign::Nvidia,
        needs: &[],
        gap: &[(VIDEO_DRIVERS, Is::Without("nvidia"))],
        then: Then::Guide,
    },
    Check {
        key: "bluetooth",
        sign: Sign::Bluetooth,
        needs: &[],
        gap: &[(BLUETOOTH, Is::Off)],
        then: Then::turn_on(BLUETOOTH),
    },
    Check {
        key: "fingerprint",
        sign: Sign::Fingerprint,
        needs: &[],
        gap: &[(FPRINTD, Is::Off)],
        then: Then::turn_on(FPRINTD),
    },
    // The evaluation stops when this daemon runs next to TLP or auto-cpufreq.
    Check {
        key: "power",
        sign: Sign::Battery,
        needs: &[],
        gap: &[
            (POWER_PROFILES, Is::Off),
            (TLP, Is::NotOn),
            (AUTO_CPUFREQ, Is::NotOn),
            (TUNED, Is::NotOn),
        ],
        then: Then::turn_on(POWER_PROFILES),
    },
    Check {
        key: "trim",
        sign: Sign::Trim,
        needs: &[],
        gap: &[(FSTRIM, Is::Off)],
        then: Then::turn_on(FSTRIM),
    },
    Check {
        key: "fwupd",
        sign: Sign::Uefi,
        needs: &[],
        gap: &[(FWUPD, Is::Off)],
        then: Then::turn_on(FWUPD),
    },
    Check {
        key: "kvm",
        sign: Sign::Vmx,
        needs: &[(LIBVIRTD, Is::On)],
        gap: &[(KERNEL_MODULES, Is::Without("kvm-intel"))],
        then: Then::load_module("[ \"kvm-intel\" ]"),
    },
    Check {
        key: "kvm",
        sign: Sign::Svm,
        needs: &[(LIBVIRTD, Is::On)],
        gap: &[(KERNEL_MODULES, Is::Without("kvm-amd"))],
        then: Then::load_module("[ \"kvm-amd\" ]"),
    },
];

struct Check {
    key: &'static str,
    sign: Sign,
    /// Without these the check is not about this configuration.
    needs: &'static [(&'static str, Is)],
    /// What holds, all of it, when the configuration misses something. The first option is what
    /// this nixpkgs must have.
    gap: &'static [(&'static str, Is)],
    then: Then,
}

#[derive(Clone, Copy)]
enum Then {
    /// An option that is managed or staged here is never set.
    Set {
        option: &'static str,
        input: &'static str,
        mode: InputMode,
    },
    /// Generation, licence and laptop mode are questions that only the user can answer.
    Guide,
}

#[derive(Serialize)]
struct Shown {
    key: &'static str,
    #[serde(flatten)]
    outcome: Outcome,
}

#[derive(Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
enum Outcome {
    Fine,
    Stage {
        option: &'static str,
        input: &'static str,
        mode: String,
    },
    Guide,
}

impl Then {
    const fn turn_on(option: &'static str) -> Self {
        Self::Set {
            option,
            input: "true",
            mode: InputMode::Typed,
        }
    }

    /// The type of the option names an attribute set first, so a list has no typed form.
    const fn load_module(input: &'static str) -> Self {
        Self::Set {
            option: KERNEL_MODULES,
            input,
            mode: InputMode::Expression,
        }
    }
}

impl Check {
    fn options(&self) -> impl Iterator<Item = &'static str> {
        self.needs.iter().chain(self.gap).map(|(option, _)| *option)
    }
}

impl OptionModel {
    pub(in crate::models::options) fn checked_hardware(
        &self,
        signs: &[Sign],
        touched: &[String],
    ) -> Value {
        let shown = CHECKS
            .iter()
            .filter(|check| signs.contains(&check.sign))
            .filter_map(|check| {
                Some(Shown {
                    key: check.key,
                    outcome: self.outcome(check, touched)?,
                })
            });

        json!(shown.collect::<Vec<_>>())
    }

    /// `None` while a value is not known, and for an option that this nixpkgs does not have.
    fn outcome(&self, check: &Check, touched: &[String]) -> Option<Outcome> {
        let (wanted, _) = check.gap.first()?;
        self.setting(wanted)?;

        let is_known = check.options().all(|option| {
            self.setting(option)
                .is_none_or(|(_, value)| matches!(value.state, ValueState::Ready))
        });

        let holds =
            |values: &[(&str, Is)]| values.iter().all(|(option, is)| self.finds(option, *is));

        if !is_known || !holds(check.needs) {
            return None;
        }

        if !holds(check.gap) {
            return Some(Outcome::Fine);
        }

        match check.then {
            Then::Set {
                option,
                input,
                mode,
            } => (!touched.iter().any(|name| name == option)).then(|| Outcome::Stage {
                option,
                input,
                mode: mode.to_string(),
            }),
            Then::Guide => Some(Outcome::Guide),
        }
    }

    pub(super) fn list_lacks(&self, option: &str, entry: &str) -> bool {
        self.row_values()
            .current_value(&OptionName::from(option))
            .and_then(Value::as_array)
            .is_some_and(|list| !list.iter().any(|item| item == entry))
    }
}

pub(in crate::models::options) fn options_checked(signs: &[Sign]) -> BTreeSet<&'static str> {
    CHECKS
        .iter()
        .filter(|check| signs.contains(&check.sign))
        .flat_map(Check::options)
        .collect()
}

#[cfg(test)]
pub mod tests;
