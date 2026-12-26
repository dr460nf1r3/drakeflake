use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::facts::Facts;
use crate::mounts::Mount;
use crate::pci::DeviceKind;

/// Folders for disks that come and go, and for the mounts of containers.
const PASSING: [&str; 5] = [
    "/run",
    "/media",
    "/nix/store",
    "/var/lib/docker",
    "/var/lib/containers",
];
/// The names that `Facts` reads. Any other one may exist although it is not known here.
const READ_NAMES: [&str; 4] = [
    "/dev/disk/by-uuid/",
    "/dev/disk/by-label/",
    "/dev/disk/by-partuuid/",
    "/dev/disk/by-partlabel/",
];

/// What the configuration says about the hardware.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Configured {
    pub mounts: Vec<ConfiguredMount>,
    pub swaps: Vec<ConfiguredSwap>,
    /// `None` for a system without an initrd.
    pub initrd_modules: Option<Vec<String>>,
    /// USB ids such as `06CB:00BD` that the fprintd of this nixpkgs knows.
    pub fingerprint_readers: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfiguredMount {
    pub point: String,
    pub device: Option<String>,
    pub options: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfiguredSwap {
    pub device: String,
    /// Another one than `device` when the swap is encrypted.
    pub real_device: String,
    pub options: Vec<String>,
}

/// What the user has to look at. The app changes nothing for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "key", rename_all = "kebab-case")]
pub enum Finding {
    NoDriver {
        kind: DeviceKind,
        /// Vendor and device, such as `14c3:0616`.
        id: String,
    },
    MissingDisk {
        point: String,
        device: String,
    },
    MissingSwap {
        device: String,
    },
    ExtraMount {
        point: String,
        device: String,
    },
    ExtraSwap {
        device: String,
    },
    InitrdModule {
        module: String,
    },
}

impl Facts {
    /// Without `configured`, only what the hardware alone tells.
    #[must_use = "only compares"]
    pub fn findings(&self, configured: Option<&Configured>) -> Vec<Finding> {
        let mut found = self.without_driver();

        if let Some(configured) = configured {
            found.extend(self.missing_disks(configured));
            found.extend(self.missing_swaps(configured));
            found.extend(self.extra_mounts(configured));
            found.extend(self.extra_swaps(configured));
            found.extend(self.initrd_modules(configured));
        }

        found
    }

    fn without_driver(&self) -> Vec<Finding> {
        self.pci
            .iter()
            .flatten()
            .filter(|device| device.driver.is_none())
            .filter_map(|device| {
                Some(Finding::NoDriver {
                    kind: device.kind()?,
                    id: device.id()?,
                })
            })
            .collect()
    }

    fn missing_disks(&self, configured: &Configured) -> Vec<Finding> {
        configured
            .mounts
            .iter()
            .filter(|mount| !may_be_missing(&mount.options))
            .filter_map(|mount| {
                let device = mount.device.as_ref()?;

                self.is_gone(device).then(|| Finding::MissingDisk {
                    point: mount.point.clone(),
                    device: device.clone(),
                })
            })
            .collect()
    }

    fn missing_swaps(&self, configured: &Configured) -> Vec<Finding> {
        configured
            .swaps
            .iter()
            .filter(|swap| !may_be_missing(&swap.options) && self.is_gone(&swap.device))
            .map(|swap| Finding::MissingSwap {
                device: swap.device.clone(),
            })
            .collect()
    }

    fn is_gone(&self, device: &str) -> bool {
        READ_NAMES.iter().any(|folder| device.starts_with(folder))
            && self
                .disk_links
                .as_ref()
                .is_some_and(|links| !links.contains_key(Path::new(device)))
    }

    fn extra_mounts(&self, configured: &Configured) -> Vec<Finding> {
        let is_known = |mount: &Mount| {
            configured
                .mounts
                .iter()
                .any(|known| Path::new(&known.point) == mount.point)
        };

        let mut mounts: Vec<&Mount> = self
            .mounts
            .iter()
            .flatten()
            .filter(|mount| {
                !mount.is_bind
                    && self.is_fixed_disk(&mount.device)
                    && !PASSING.iter().any(|folder| mount.point.starts_with(folder))
                    && !is_known(mount)
            })
            .collect();

        mounts.sort_by_key(|mount| &mount.point);
        mounts.dedup_by_key(|mount| &mount.point);

        mounts
            .into_iter()
            .map(|mount| Finding::ExtraMount {
                point: mount.point.display().to_string(),
                device: mount.device.clone(),
            })
            .collect()
    }

    fn is_fixed_disk(&self, device: &str) -> bool {
        device.strip_prefix("/dev/").is_some_and(|name| {
            !name.starts_with("loop")
                && !self
                    .disks
                    .iter()
                    .flatten()
                    .any(|disk| disk.removable && name.starts_with(&disk.name))
        })
    }

    /// Nothing while a configured device is not known here, since it can be the active one.
    fn extra_swaps(&self, configured: &Configured) -> Vec<Finding> {
        let known: Option<Vec<PathBuf>> = configured
            .swaps
            .iter()
            .flat_map(|swap| [&swap.device, &swap.real_device])
            .map(|device| self.resolved(Path::new(device)))
            .collect();

        let Some(known) = known else {
            return Vec::new();
        };

        self.swaps
            .iter()
            .flatten()
            .filter(|active| !known.contains(active))
            .map(|active| active.display().to_string())
            .filter(|device| !device.starts_with("/dev/zram"))
            .map(|device| Finding::ExtraSwap { device })
            .collect()
    }

    /// `None` for a name that is not read here, such as `/dev/disk/by-id/…` or `/dev/pool/swap`.
    fn resolved(&self, device: &Path) -> Option<PathBuf> {
        if let Some(target) = self.disk_links.as_ref().and_then(|links| links.get(device)) {
            return Some(target.clone());
        }

        let is_plain = device.parent() == Some(Path::new("/dev")) || !device.starts_with("/dev");
        is_plain.then(|| device.to_path_buf())
    }

    fn initrd_modules(&self, configured: &Configured) -> Vec<Finding> {
        let Some(known) = &configured.initrd_modules else {
            return Vec::new();
        };

        // The kernel takes `-` and `_` for the same.
        let spelled = |name: &str| name.replace('-', "_");

        let mut modules: Vec<&String> = self
            .pci
            .iter()
            .flatten()
            .filter(|device| device.is_needed_to_start())
            .filter_map(|device| device.module.as_ref())
            .filter(|module| !known.iter().any(|name| spelled(name) == spelled(module)))
            .collect();

        modules.sort();
        modules.dedup();

        modules
            .into_iter()
            .map(|module| Finding::InitrdModule {
                module: module.clone(),
            })
            .collect()
    }
}

/// The system starts without such a disk.
fn may_be_missing(options: &[String]) -> bool {
    options
        .iter()
        .any(|option| option == "nofail" || option == "noauto")
}

#[cfg(test)]
mod tests;
