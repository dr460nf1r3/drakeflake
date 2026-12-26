use std::fs;
use std::path::Path;

use crate::files::value;

pub const DMI: &str = "sys/class/dmi/id";
const CPU_INFO: &str = "proc/cpuinfo";
const VIRTUAL_VENDORS: [&str; 5] = ["qemu", "vmware", "innotek", "xen", "bochs"];
/// Vendors that write a type number into `product_name` and the model into `product_version`.
const MODEL_IN_VERSION: [&str; 2] = ["lenovo", "system76"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cpu {
    Amd,
    Intel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Real,
    Virtual,
}

/// The processor flag that says that virtual machines can run on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Virtualisation {
    /// Of Intel.
    Vmx,
    /// Of AMD.
    Svm,
}

/// A name that is not known is empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Machine {
    pub vendor: String,
    pub model: String,
    pub board: String,
    pub cpu: Option<Cpu>,
}

impl Machine {
    /// Reads `/sys` and `/proc` below `root`. `None` for a virtual machine and without a vendor.
    #[must_use = "only reads files"]
    pub fn read(root: &Path) -> Option<Self> {
        let (machine, platform) = Self::with_platform(root);

        (platform != Some(Platform::Virtual) && !machine.vendor.is_empty()).then_some(machine)
    }

    pub(crate) fn with_platform(root: &Path) -> (Self, Option<Platform>) {
        let field = |name: &str| value(&root.join(DMI).join(name)).unwrap_or_default();

        let vendor = field("sys_vendor");
        let cpu_info = fs::read_to_string(root.join(CPU_INFO)).unwrap_or_default();
        let maker = vendor.to_ascii_lowercase();

        let model = if MODEL_IN_VERSION.contains(&maker.as_str()) {
            field("product_version")
        } else {
            field("product_name")
        };

        let machine = Self {
            vendor,
            model,
            board: field("board_name"),
            cpu: match cpu_field(&cpu_info, "vendor_id") {
                Some("AuthenticAMD") => Some(Cpu::Amd),
                Some("GenuineIntel") => Some(Cpu::Intel),
                Some(_) | None => None,
            },
        };

        (machine, platform(&maker, &cpu_info))
    }
}

pub fn virtualisation(root: &Path) -> Option<Virtualisation> {
    let cpu_info = fs::read_to_string(root.join(CPU_INFO)).ok()?;

    cpu_field(&cpu_info, "flags")?
        .split(' ')
        .find_map(|flag| match flag {
            "vmx" => Some(Virtualisation::Vmx),
            "svm" => Some(Virtualisation::Svm),
            _ => None,
        })
}

fn platform(maker: &str, cpu_info: &str) -> Option<Platform> {
    if VIRTUAL_VENDORS.iter().any(|name| maker.starts_with(name)) {
        return Some(Platform::Virtual);
    }

    let flags = cpu_field(cpu_info, "flags")?;

    Some(if flags.split(' ').any(|flag| flag == "hypervisor") {
        Platform::Virtual
    } else {
        Platform::Real
    })
}

fn cpu_field<'a>(cpu_info: &'a str, name: &str) -> Option<&'a str> {
    cpu_info.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        (key.trim() == name).then(|| value.trim())
    })
}

#[cfg(test)]
mod tests;
