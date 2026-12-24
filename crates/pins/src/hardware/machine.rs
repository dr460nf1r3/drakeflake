use std::fs;
use std::path::Path;

const DMI: &str = "sys/class/dmi/id";
const CPU_INFO: &str = "proc/cpuinfo";
const VIRTUAL_VENDORS: [&str; 5] = ["qemu", "vmware", "innotek", "xen", "bochs"];
/// Vendors that write a type number into `product_name` and the model into `product_version`.
const MODEL_IN_VERSION: [&str; 2] = ["lenovo", "system76"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cpu {
    Amd,
    Intel,
}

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
        let field = |name: &str| {
            fs::read_to_string(root.join(DMI).join(name))
                .unwrap_or_default()
                .trim()
                .replace(char::is_control, "")
        };

        let vendor = field("sys_vendor");
        let cpu_info = fs::read_to_string(root.join(CPU_INFO)).unwrap_or_default();
        let squashed = squash(&vendor);

        if vendor.is_empty()
            || VIRTUAL_VENDORS
                .iter()
                .any(|name| squashed.starts_with(name))
            || cpu_field(&cpu_info, "flags")
                .is_some_and(|flags| flags.split(' ').any(|flag| flag == "hypervisor"))
        {
            return None;
        }

        let model = if MODEL_IN_VERSION.contains(&squashed.as_str()) {
            field("product_version")
        } else {
            field("product_name")
        };

        Some(Self {
            vendor,
            model,
            board: field("board_name"),
            cpu: match cpu_field(&cpu_info, "vendor_id") {
                Some("AuthenticAMD") => Some(Cpu::Amd),
                Some("GenuineIntel") => Some(Cpu::Intel),
                Some(_) | None => None,
            },
        })
    }
}

/// Lower case letters and digits only.
pub(super) fn squash(text: &str) -> String {
    text.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|ch| ch.to_ascii_lowercase())
        .collect()
}

fn cpu_field<'a>(cpu_info: &'a str, name: &str) -> Option<&'a str> {
    cpu_info.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        (key.trim() == name).then(|| value.trim())
    })
}

#[cfg(test)]
mod tests;
