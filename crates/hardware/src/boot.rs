use std::fs;
use std::path::Path;

use crate::files::{entries, value};

const FIRMWARE: &str = "sys/firmware";
/// The GUID is that of the global variables of the UEFI specification.
const SECURE_BOOT: &str =
    "sys/firmware/efi/efivars/SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c";
const TPM: &str = "sys/class/tpm/tpm0/tpm_version_major";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Firmware {
    Uefi,
    Bios,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecureBoot {
    On,
    Off,
}

pub fn firmware(root: &Path) -> Option<Firmware> {
    let names = entries(&root.join(FIRMWARE))?;

    Some(if names.iter().any(|(name, _)| name == "efi") {
        Firmware::Uefi
    } else {
        Firmware::Bios
    })
}

/// Four bytes of attributes come before the value.
pub fn secure_boot(root: &Path) -> Option<SecureBoot> {
    match fs::read(root.join(SECURE_BOOT)).ok()?.get(4)? {
        0 => Some(SecureBoot::Off),
        1 => Some(SecureBoot::On),
        _ => None,
    }
}

/// The major version, 1 or 2.
pub fn tpm(root: &Path) -> Option<u8> {
    value(&root.join(TPM))?.parse().ok()
}
