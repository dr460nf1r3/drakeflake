use std::path::{Path, PathBuf};

use drakeflake_edit::ImportedBy;
use drakeflake_flake::{HostFiles, Nix, Target, host_files, lists_file, source_prefix};

use super::super::Hub;
use super::super::editor::local_copy;
use super::error::OwnFileError;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Hosts {
    pub names: Vec<String>,
    /// Other hosts can import the file too, but do not tell.
    pub incomplete: bool,
}

pub struct Imports {
    dir: PathBuf,
    host: String,
    files: HostFiles,
    /// Without it, the files of Home Manager users can be among those of the host.
    listed: bool,
    incomplete: bool,
}

impl Imports {
    pub fn read(hub: &Hub, nix: &Nix, target: &Target, dir: &Path) -> Result<Self, OwnFileError> {
        let mut files = match host_files(nix, target) {
            Ok(files) => files,
            Err(error) if error.is_cancelled() => return Err(error.into()),
            Err(error) => {
                log::warn!("cannot tell which hosts import a file: {error}");
                HostFiles::new()
            }
        };

        let incomplete = !files.contains_key(&target.host) || files.values().any(Option::is_none);

        let own = files.entry(target.host.clone()).or_default();

        let listed = own.is_some();

        if !listed {
            *own = files_with_settings(hub, target);
        }

        Ok(Self {
            dir: dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf()),
            host: target.host.to_string(),
            files,
            listed,
            incomplete,
        })
    }

    pub fn of(&self, name: &str) -> Hosts {
        let relative = source_prefix(&self.dir).join(name);
        let mut hosts = Hosts {
            names: Vec::new(),
            incomplete: self.incomplete,
        };

        for (host, files) in &self.files {
            let imports = files.iter().flatten().any(|file| {
                lists_file(core::slice::from_ref(file), &relative)
                    && self.name_of(file).is_some_and(|own| own == name)
            });

            if imports {
                hosts.names.push(host.to_string());
            }
        }

        // A module of a Home Manager user is not among the files of the system.
        if !hosts.names.contains(&self.host) {
            hosts.names.push(self.host.clone());
            hosts.incomplete = true;
        }

        hosts
    }

    /// The files of the flake folder that the loaded host imports.
    pub fn own_files(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .files
            .iter()
            .filter(|(host, _)| host.as_str() == self.host)
            .flat_map(|(_, files)| files.iter().flatten())
            .filter_map(|file| self.name_of(file))
            .collect();

        names.sort();
        names.dedup();
        names
    }

    pub fn imported_by(&self, name: &str) -> ImportedBy {
        if self.listed && self.own_files().iter().any(|own| own == name) {
            ImportedBy::System
        } else {
            ImportedBy::Unknown
        }
    }

    pub fn name_of(&self, file: &str) -> Option<String> {
        let local = local_copy(file, &self.dir)?.canonicalize().ok()?;
        Some(local.strip_prefix(&self.dir).ok()?.to_str()?.to_owned())
    }
}

/// What the cached values know, for a system that does not list its modules.
fn files_with_settings(hub: &Hub, target: &Target) -> Option<Vec<String>> {
    let values = hub
        .caches()
        .for_target(target)
        .values(&target.kind.into())?;

    Some(
        values
            .user_set()
            .flat_map(|(_, files)| files.iter().cloned())
            .collect(),
    )
}
