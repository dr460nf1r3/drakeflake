use std::path::{Path, PathBuf};

use drakeflake_checkup::FLAKE_FILE;
use drakeflake_edit::{EditError, ImportedBy, Module};
use drakeflake_flake::{HostFiles, Nix, SystemKind, Target, host_files, lists_file, source_prefix};
use drakeflake_render::OptionName;

use super::super::Hub;
use super::super::changeset::{FileError, inside, shown_name};
use super::super::editor::local_copy;
use super::error::OwnFileError;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Hosts {
    pub names: Vec<String>,
    /// Other hosts can import the file too, but do not tell.
    pub incomplete: bool,
}

/// The text of a file of the user, with what a name in it stands for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnFile {
    /// Relative to the flake folder.
    pub name: String,
    pub text: String,
    pub imported_by: ImportedBy,
}

/// A file that the host imports. One that cannot be written can still set an option.
pub struct Imported {
    pub file: OwnFile,
    pub is_generated: bool,
    pub refusal: Option<String>,
}

/// The files of a flake folder, each read once.
pub struct Files {
    dir: PathBuf,
    /// `None` for a look, which asks no evaluation. Its plan does.
    imports: Option<Imports>,
    imported: Vec<Imported>,
}

struct Imports {
    /// The flake folder with every link resolved.
    root: PathBuf,
    target: Target,
    files: HostFiles,
    own_files: Vec<String>,
    /// Without it, the files of Home Manager users can be among those of the host.
    listed: bool,
    incomplete: bool,
}

impl OwnFile {
    pub const fn module(&self) -> Module<'_> {
        Module::new(self.text.as_str(), self.imported_by)
    }
}

impl Imported {
    fn read(dir: &Path, name: &str, imported_by: ImportedBy) -> Self {
        let read = inside(dir, Path::new(name)).and_then(|file| file.read_own());

        let (text, is_generated, refusal) = match read {
            Ok(text) => (text, false, None),
            Err(error) => (
                std::fs::read_to_string(dir.join(name)).unwrap_or_default(),
                matches!(error, FileError::Generated(_)),
                Some(error.to_string()),
            ),
        };

        Self {
            file: OwnFile {
                name: name.to_owned(),
                text,
                imported_by,
            },
            is_generated,
            refusal,
        }
    }

    pub fn own(&self) -> Result<&OwnFile, OwnFileError> {
        self.refusal.as_deref().map_or_else(
            || Ok(&self.file),
            |refusal| Err(OwnFileError::other(refusal)),
        )
    }

    /// `flake.nix` holds modules at most in the arguments of a function.
    pub fn takes_settings(&self) -> bool {
        !self.is_generated && self.file.name != FLAKE_FILE
    }

    pub fn may_set(&self, option: &OptionName) -> bool {
        // A name that can stand for the option counts, since a second setting would be worse.
        matches!(
            self.file.module().check_sets(option),
            Ok(()) | Err(EditError::Owner)
        )
    }
}

impl Files {
    pub const fn look(dir: PathBuf) -> Self {
        Self {
            dir,
            imports: None,
            imported: Vec::new(),
        }
    }

    pub fn read(hub: &Hub, nix: &Nix, target: &Target, dir: PathBuf) -> Result<Self, OwnFileError> {
        let imports = Imports::read(hub, nix, target, &dir)?;

        let imported = imports
            .own_files
            .iter()
            .map(|name| Imported::read(&dir, name, imports.imported_by(name)))
            .collect();

        Ok(Self {
            dir,
            imports: Some(imports),
            imported,
        })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// `path` can be relative to the flake folder.
    pub fn open(&self, path: &Path) -> Result<OwnFile, FileError> {
        let file = inside(&self.dir, path)?;

        let known = self
            .imported
            .iter()
            .find(|each| each.refusal.is_none() && each.file.name == file.name);

        if let Some(known) = known {
            return Ok(known.file.clone());
        }

        Ok(OwnFile {
            text: file.read_own()?,
            imported_by: self.imported_by(&file.name),
            name: file.name,
        })
    }

    /// Fails with the reason when the file does not set `option`.
    pub fn open_with(&self, path: &Path, option: &OptionName) -> Result<OwnFile, OwnFileError> {
        let file = self.open(path)?;
        file.module().check_sets(option)?;
        Ok(file)
    }

    pub fn imported(&self) -> &[Imported] {
        &self.imported
    }

    pub fn takers(&self) -> impl Iterator<Item = &Imported> {
        self.imported.iter().filter(|each| each.takes_settings())
    }

    /// A file that the evaluation names for a setting. The system does not list the modules of a
    /// Home Manager user.
    pub fn named(&self, path: &Path) -> Imported {
        let name =
            inside(&self.dir, path).map_or_else(|_| shown_name(&self.dir, path), |file| file.name);

        Imported::read(&self.dir, &name, self.imported_by(&name))
    }

    pub fn is_imported(&self, name: &str) -> bool {
        self.imports
            .as_ref()
            .is_some_and(|imports| imports.own_files.iter().any(|own| own == name))
    }

    pub fn imported_by(&self, name: &str) -> ImportedBy {
        // The caller names files that set an option, and the plan finds out who imports them.
        self.imports
            .as_ref()
            .map_or(ImportedBy::HomeManager, |imports| imports.imported_by(name))
    }

    pub fn hosts_of(&self, name: &str) -> Hosts {
        self.imports
            .as_ref()
            .map(|imports| imports.hosts_of(name))
            .unwrap_or_default()
    }

    /// The name of a file of the flake in the store.
    pub fn name_of(&self, file: &str) -> Option<String> {
        self.imports.as_ref()?.name_of(file)
    }
}

impl Imports {
    fn read(hub: &Hub, nix: &Nix, target: &Target, dir: &Path) -> Result<Self, OwnFileError> {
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

        let mut imports = Self {
            root: dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf()),
            target: target.clone(),
            own_files: Vec::new(),
            files,
            listed,
            incomplete,
        };

        let mut own_files: Vec<String> = imports
            .of_host()
            .iter()
            .filter_map(|file| imports.name_of(file))
            .collect();

        own_files.sort();
        own_files.dedup();
        imports.own_files = own_files;
        Ok(imports)
    }

    fn of_host(&self) -> &[String] {
        self.files
            .get(&self.target.host)
            .and_then(Option::as_deref)
            .unwrap_or_default()
    }

    fn hosts_of(&self, name: &str) -> Hosts {
        let relative = source_prefix(&self.root).join(name);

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
        if !hosts
            .names
            .iter()
            .any(|host| host == self.target.host.as_str())
        {
            hosts.names.push(self.target.host.to_string());
            hosts.incomplete = true;
        }

        hosts
    }

    fn imported_by(&self, name: &str) -> ImportedBy {
        // No name leaves out the user where the configuration belongs to one.
        if self.target.kind == SystemKind::Home {
            return ImportedBy::System;
        }

        if !self.listed {
            return ImportedBy::Unknown;
        }

        // A copy in the store that is not recognised is still a file of the system.
        let relative = source_prefix(&self.root).join(name);

        if self.own_files.iter().any(|own| own == name) || lists_file(self.of_host(), &relative) {
            ImportedBy::System
        } else {
            ImportedBy::HomeManager
        }
    }

    fn name_of(&self, file: &str) -> Option<String> {
        let local = local_copy(file, &self.root)?.canonicalize().ok()?;
        Some(local.strip_prefix(&self.root).ok()?.to_str()?.to_owned())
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
