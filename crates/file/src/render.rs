mod customised;
mod flake_modules;
mod more_packages;
mod sources;

use std::collections::BTreeMap;
use std::path::PathBuf;

pub use customised::{OVERLAYS_PATH, PatchText, customised};
use customised::{customised_binding, customised_packages, overlays, package, patch_files};
use drakeflake_config::{LayoutConfig, LayoutMode};
use drakeflake_plan::{HEADER, STATE_PREFIX};
use drakeflake_render::{HostName, NixValue, SpecialisationName, render_list, split_option_name};
use drakeflake_state::{ManagedState, Priority};
use flake_modules::import_modules;
pub use flake_modules::module_expression;
use log::debug;
use more_packages::{more_packages, setting};
use sources::{hardware_modules, package_sources, pinned_packages};

use crate::error::FileError;
use crate::file_list::FILES_PREFIX;
use crate::layout::{ModuleKind, file_for, packages_file};
use crate::marker::{IMPORT_MARKER, IMPORT_MARKER_COMMENT};
use crate::module::{self, Body, Setting};
use crate::option::{ManagedOptionExt, apply_over};
use crate::paths::{DEFAULT_FOLDER, FOLDER_ENTRY};
use crate::rendered::{Rendered, RenderedFile};

/// A guard against pathological input, not a practical limit, since a real configuration is a few kilobytes.
const MAX_STATE_LINE: usize = 4 * 1024 * 1024;

struct Placed {
    file: Option<String>,
    host: Option<HostName>,
    setting: Setting,
    /// Definitions the setting refers to.
    bindings: Vec<String>,
}

#[derive(Clone, Copy)]
struct Scope<'a> {
    state: &'a ManagedState,
    specialisation: Option<Inherits<'a>>,
}

#[derive(Clone, Copy)]
struct Inherits<'a> {
    name: &'a SpecialisationName,
    base: &'a ManagedState,
}

impl<'a> Scope<'a> {
    fn path(self, option: &str) -> String {
        self.specialisation
            .map_or_else(|| option.to_owned(), |inner| inner.name.option_path(option))
    }

    /// Only the configuration itself holds other sources.
    fn normal(self) -> Option<&'a ManagedState> {
        self.specialisation.is_none().then_some(self.state)
    }

    fn installs(self) -> bool {
        !self.state.packages.is_empty()
            || self.normal().is_some_and(|normal| {
                !normal.pinned.is_empty() || customised_packages(normal).next().is_some()
            })
    }
}

pub trait ManagedStateExt {
    fn render(&self) -> Result<String, Vec<FileError>>;

    fn render_layout(
        &self,
        layout: &LayoutConfig,
        folder: Option<&str>,
    ) -> Result<Rendered, Vec<FileError>> {
        self.render_module(layout, folder, ModuleKind::System)
    }

    fn render_module(
        &self,
        layout: &LayoutConfig,
        folder: Option<&str>,
        kind: ModuleKind,
    ) -> Result<Rendered, Vec<FileError>>;
}

impl ManagedStateExt for ManagedState {
    fn render(&self) -> Result<String, Vec<FileError>> {
        let single = LayoutConfig {
            mode: LayoutMode::Single,
            rules: Vec::new(),
        };

        self.render_layout(&single, Some(DEFAULT_FOLDER))
            .map(|rendered| rendered.entry)
    }

    fn render_module(
        &self,
        layout: &LayoutConfig,
        folder: Option<&str>,
        kind: ModuleKind,
    ) -> Result<Rendered, Vec<FileError>> {
        let (bindings, modules) = hardware_modules(self).map_err(|error| vec![error])?;
        let mut entry = Body {
            bindings,
            modules,
            preamble: vec![IMPORT_MARKER_COMMENT.to_owned(), IMPORT_MARKER.to_owned()],
            ..Body::default()
        };

        import_modules(self, kind, &mut entry);
        let mut files: BTreeMap<String, Body> = BTreeMap::new();

        for placed in assignments(self, layout, kind, folder)? {
            // Beside a folder entry, a rule for `default.nix` names the entry itself.
            let part = placed
                .file
                .filter(|file| folder.is_some() || file != FOLDER_ENTRY);

            let body = part.map_or(&mut entry, |file| {
                let path = match folder {
                    Some(folder) => format!("{folder}/{file}"),
                    None => file,
                };

                files.entry(path).or_default()
            });

            // Several lists in one file refer to the same definition.
            for binding in placed.bindings {
                if !body.bindings.contains(&binding) {
                    body.bindings.push(binding);
                }
            }

            // The condition reads `networking.hostName`, which a home does not have.
            match placed.host.filter(|_| kind == ModuleKind::System) {
                Some(host) => body.hosts.entry(host).or_default().push(placed.setting),
                None => body.shared.push(placed.setting),
            }
        }

        entry.imports = files.keys().cloned().collect();
        let patches = patch_files(self, folder);
        let listed: Vec<String> = patches
            .iter()
            .map(|patch| patch.path.display().to_string())
            .chain(entry.imports.iter().cloned())
            .collect();

        let entry_header = entry_header(self, &listed)?;
        let entry_name =
            folder.map_or_else(|| FOLDER_ENTRY.to_owned(), |folder| format!("{folder}.nix"));

        let part_header = format!("{HEADER}# Part of the settings imported by {entry_name}.\n");

        debug!(
            "rendered {} layout: {} entry settings, {} part files",
            layout.mode,
            entry.shared.len() + entry.hosts.values().map(Vec::len).sum::<usize>(),
            files.len()
        );

        Ok(Rendered {
            entry: module::module_text(&entry_header, &entry),
            parts: files
                .into_iter()
                .map(|(path, body)| RenderedFile {
                    path: PathBuf::from(path),
                    text: module::module_text(&part_header, &body),
                })
                .chain(patches)
                .collect(),
        })
    }
}

/// The folder of the generated parts, seen from one of them or from the entry.
fn parts_from(file: Option<&str>, folder: Option<&str>) -> String {
    match (file, folder) {
        (Some(file), _) => "../".repeat(file.matches('/').count()),
        (None, Some(folder)) => format!("{folder}/"),
        (None, None) => String::new(),
    }
}

/// The folder of the entry, where a relative path that the user typed starts.
fn to_entry(file: Option<&str>, folder: Option<&str>) -> String {
    file.map_or_else(String::new, |file| {
        "../".repeat(file.matches('/').count() + usize::from(folder.is_some()))
    })
}

fn packages_setting(
    scope: Scope<'_>,
    layout: &LayoutConfig,
    folder: Option<&str>,
    option: &str,
) -> Result<Placed, Vec<FileError>> {
    let normal = scope.normal();
    let own = scope.state.packages.iter();

    let packages = all(own
        .map(|attr| package(attr).map(NixValue::Raw))
        .chain(normal.into_iter().flat_map(customised_packages).map(Ok))
        .chain(normal.map(pinned_packages).unwrap_or_default()))?;

    let path = scope.path(option);
    let list = render_list(&packages);

    let (file, text) = scope.specialisation.map_or_else(
        || (packages_file(layout, option), list.clone()),
        |Inherits { name: _, base }| {
            let base = base
                .options
                .get(option)
                .map(ManagedOptionExt::effective_priority);

            (
                file_for(layout, &path),
                apply_over(Priority::Merge, base, list.clone()),
            )
        },
    );

    let mut bindings = normal.map(package_sources).unwrap_or_default();

    if let Some(normal) = normal {
        let customised = customised_binding(normal, &parts_from(file.as_deref(), folder));
        bindings.extend(customised.map_err(|error| vec![error])?);
    }

    Ok(Placed {
        file,
        bindings,
        ..setting(scope, layout, option, text)
    })
}

/// The values, or every error and not only the first.
fn all(
    values: impl Iterator<Item = Result<NixValue, FileError>>,
) -> Result<Vec<NixValue>, Vec<FileError>> {
    let (values, errors): (Vec<_>, Vec<_>) = values.partition(Result::is_ok);

    if errors.is_empty() {
        Ok(values.into_iter().flatten().collect())
    } else {
        Err(errors.into_iter().filter_map(Result::err).collect())
    }
}

fn overlays_setting(
    state: &ManagedState,
    layout: &LayoutConfig,
    folder: Option<&str>,
) -> Result<Option<Placed>, FileError> {
    let file = file_for(layout, OVERLAYS_PATH);
    let value = overlays(state, &parts_from(file.as_deref(), folder))?;

    Ok(value.map(|value| Placed {
        file,
        host: None,
        setting: Setting {
            path: split_option_name(OVERLAYS_PATH),
            value,
        },
        bindings: Vec::new(),
    }))
}

fn assignments(
    state: &ManagedState,
    layout: &LayoutConfig,
    kind: ModuleKind,
    folder: Option<&str>,
) -> Result<Vec<Placed>, Vec<FileError>> {
    let inner = state.specialisations.iter().map(|(name, inner)| Scope {
        state: inner,
        specialisation: Some(Inherits { name, base: state }),
    });

    let scopes = core::iter::once(Scope {
        state,
        specialisation: None,
    })
    .chain(inner);

    let mut out = Vec::with_capacity(state.option_count() + 1);
    let mut errors = Vec::new();

    match overlays_setting(state, layout, folder) {
        Ok(placed) => out.extend(placed),
        Err(error) => errors.push(error),
    }

    for scope in scopes {
        if scope.installs() {
            match packages_setting(scope, layout, folder, kind.packages_path()) {
                Ok(placed) => out.push(placed),
                Err(mut failed) => errors.append(&mut failed),
            }
        }

        match more_packages(scope, layout, folder) {
            Ok(mut placed) => out.append(&mut placed),
            Err(mut failed) => errors.append(&mut failed),
        }

        for (name, option) in &scope.state.options {
            let path = scope.path(name.as_str());
            let file = file_for(layout, &path);
            let option = option.with_paths_from(&to_entry(file.as_deref(), folder));

            let rendered = match scope.specialisation {
                Some(Inherits { name: _, base }) => {
                    option.render_over(base.options.get(name), name.as_str())
                }
                None => option.render(name.as_str()),
            };

            match rendered {
                Ok(value) => out.push(Placed {
                    file,
                    host: option.host.clone(),
                    setting: Setting {
                        path: split_option_name(&path),
                        value,
                    },
                    bindings: Vec::new(),
                }),
                Err(source) => errors.push(FileError::Option {
                    name: path.into(),
                    source: Box::new(source),
                }),
            }
        }
    }

    if errors.is_empty() {
        Ok(out)
    } else {
        Err(errors)
    }
}

/// The state line must stay small enough for line-oriented tools.
fn entry_header(state: &ManagedState, parts: &[String]) -> Result<String, Vec<FileError>> {
    let encoded = serde_json::to_string(state).map_err(|err| vec![FileError::Encode(err)])?;
    let listed = serde_json::to_string(parts).map_err(|err| vec![FileError::Encode(err)])?;

    if encoded.len() > MAX_STATE_LINE {
        return Err(vec![FileError::StateTooLarge(encoded.len())]);
    }

    Ok(format!(
        "{HEADER}{STATE_PREFIX}{encoded}\n{FILES_PREFIX}{listed}\n"
    ))
}

#[cfg(test)]
mod tests;
