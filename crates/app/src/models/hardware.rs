use std::sync::Arc;

use drakeflake_hardware::{
    Configured, Cpu, Facts, Firmware, GraphicsVendor, Medium, PciDevice, Platform, SecureBoot,
};
use qtbridge::qobject;
use serde_json::{Value, json};

use crate::hub::hardware::HardwareMsg;
use crate::hub::{Hub, Request, hardware};
use crate::models::vec_model::handle_all;

#[derive(Default)]
pub struct HardwareModel {
    hub: Arc<Hub>,
    request: Request,
    /// `None` for a system that is not the one of this machine.
    facts: Option<Box<Facts>>,
    /// `None` until it is evaluated.
    configured: Option<Configured>,
}

impl HardwareModel {
    pub fn new(hub: Arc<Hub>) -> Self {
        Self {
            hub,
            ..Self::default()
        }
    }

    fn handle(&mut self, message: HardwareMsg) {
        match message {
            HardwareMsg::Reset => {
                self.request.reset();
                self.facts = None;
                self.configured = None;
            }
            HardwareMsg::Facts(facts) => self.facts = facts,
            HardwareMsg::Compared(reply) => {
                if let Some(configured) = self.request.answer(reply) {
                    self.configured = configured;
                }
            }
        }
    }
}

#[qobject]
impl HardwareModel {
    qproperty!("loading", Read = loading, Notify = state_changed);
    qproperty!("error", Read = error, Notify = state_changed);
    qproperty!("facts", Read = facts, Notify = state_changed);
    qproperty!("signs", Read = signs, Notify = state_changed);
    qproperty!("findings", Read = findings, Notify = state_changed);

    pub const fn loading(&self) -> bool {
        self.request.is_running()
    }

    // Why the hardware could not be compared with the configuration.
    pub fn error(&self) -> String {
        self.request.error()
    }

    pub fn facts(&self) -> Value {
        self.facts.as_deref().map_or(Value::Null, describe)
    }

    // What `hardware_checks` of the option model asks for.
    pub fn signs(&self) -> Value {
        json!(
            self.facts
                .as_ref()
                .map(|facts| facts.signs(self.configured.as_ref()))
                .unwrap_or_default()
        )
    }

    pub fn findings(&self) -> Value {
        json!(
            self.facts
                .as_ref()
                .map(|facts| facts.findings(self.configured.as_ref()))
                .unwrap_or_default()
        )
    }

    #[qsignal]
    fn state_changed(&mut self);

    #[qslot]
    pub fn drain(&mut self) {
        let messages = self.hub.mail().hardware.take();

        if handle_all(self, messages, Self::handle) {
            self.state_changed();
        }
    }

    #[qslot]
    pub fn load(&mut self) {
        self.request.ask((), hardware::look(&self.hub));
        self.state_changed();
    }
}

fn describe(facts: &Facts) -> Value {
    json!({
        "name": format!("{} {}", facts.machine.vendor, facts.machine.model).trim(),
        "virtual": facts.platform == Some(Platform::Virtual),
        "laptop": facts.is_laptop(),
        "cpu": match facts.machine.cpu {
            Some(Cpu::Amd) => "amd",
            Some(Cpu::Intel) => "intel",
            None => "",
        },
        "memory": facts.memory.unwrap_or_default(),
        "firmware": match facts.firmware {
            Some(Firmware::Uefi) => "uefi",
            Some(Firmware::Bios) => "bios",
            None => "",
        },
        "secureBoot": match facts.secure_boot {
            Some(SecureBoot::On) => "on",
            Some(SecureBoot::Off) => "off",
            None => "",
        },
        "tpm": facts.tpm.unwrap_or_default(),
        "graphics": facts.graphics().map(chip).collect::<Vec<_>>(),
        "disks": facts
            .disks
            .iter()
            .flatten()
            .filter(|disk| !disk.removable)
            .map(|disk| json!({
                "name": disk.name,
                "medium": match disk.medium {
                    Some(Medium::Solid) => "solid",
                    Some(Medium::Rotating) => "rotating",
                    None => "",
                },
                "trim": disk.trim,
            }))
            .collect::<Vec<_>>(),
        "wireless": facts.wireless.iter().flatten().next().is_some(),
        "bluetooth": facts.bluetooth.iter().flatten().next().is_some(),
        "batteries": facts.batteries.as_deref().unwrap_or_default(),
    })
}

fn chip(device: &PciDevice) -> Value {
    json!({
        "vendor": match device.graphics_vendor() {
            Some(GraphicsVendor::Amd) => "amd",
            Some(GraphicsVendor::Intel) => "intel",
            Some(GraphicsVendor::Nvidia) => "nvidia",
            None => "",
        },
        "id": device.id().unwrap_or_default(),
        "address": device.address.to_string(),
    })
}

#[cfg(test)]
mod tests;
