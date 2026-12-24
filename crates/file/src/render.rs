mod sources;

use std::collections::BTreeMap;
use std::path::PathBuf;

use drakeflake_config::{LayoutConfig, LayoutMode};
use drakeflake_plan::{HEADER, ManagedState, Priority, STATE_PREFIX};
use drakeflake_render::{HostName, NixValue, SpecialisationName, render_list, split_option_name};
use drakeflake_validate::parse_package;
use log::debug;
use sources::{hardware_modules, package_sources, pinned_packages};

use crate::error::FileError;
use crate::file_list::FILES_PREFIX;
use crate::layout::{PACKAGES_PATH, file_for, packages_file};
use crate::marker::{IMPORT_MARKER, IMPORT_MARKER_COMMENT};
use crate::module::{self, Body, Setting};
use crate::option::{Lines, ManagedOptionExt, RenderedValue, apply_over};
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
}

pub trait ManagedStateExt {
    fn render(&self) -> Result<String, Vec<FileError>>;

    fn render_layout(
        &self,
        layout: &LayoutConfig,
        folder: Option<&str>,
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

    fn render_layout(
        &self,
        layout: &LayoutConfig,
        folder: Option<&str>,
    ) -> Result<Rendered, Vec<FileError>> {
        let (bindings, modules) = hardware_modules(self).map_err(|error| vec![error])?;
        let mut entry = Body {
            bindings,
            modules,
            preamble: vec![IMPORT_MARKER_COMMENT.to_owned(), IMPORT_MARKER.to_owned()],
            ..Body::default()
        };

        let mut files: BTreeMap<String, Body> = BTreeMap::new();

        for placed in assignments(self, layout)? {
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

            body.bindings.extend(placed.bindings);

            match placed.host {
                Some(host) => body.hosts.entry(host).or_default().push(placed.setting),
                None => body.shared.push(placed.setting),
            }
        }

        entry.imports = files.keys().cloned().collect();
        let entry_header = entry_header(self, &entry.imports)?;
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
                .collect(),
        })
    }
}

fn packages_setting(scope: Scope<'_>, layout: &LayoutConfig) -> Result<Placed, Vec<FileError>> {
    let mut packages = Vec::with_capacity(scope.state.packages.len());
    let mut errors = Vec::new();

    for attr in &scope.state.packages {
        match parse_package(attr.as_str()) {
            Ok(expr) => packages.push(NixValue::Raw(expr)),
            Err(source) => errors.push(FileError::Package {
                attr: attr.clone(),
                source,
            }),
        }
    }

    for pinned in scope.normal().map(pinned_packages).unwrap_or_default() {
        match pinned {
            Ok(package) => packages.push(package),
            Err(error) => errors.push(error),
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    let path = scope.path(PACKAGES_PATH);
    let list = render_list(&packages);

    let (file, text) = scope.specialisation.map_or_else(
        || (packages_file(layout), list.clone()),
        |Inherits { name: _, base }| {
            let base = base
                .options
                .get(PACKAGES_PATH)
                .map(ManagedOptionExt::effective_priority);

            (
                file_for(layout, &path),
                apply_over(Priority::Merge, base, list.clone()),
            )
        },
    );

    Ok(Placed {
        file,
        host: None,
        setting: Setting {
            path: split_option_name(&path),
            value: RenderedValue {
                text,
                lines: Lines::Indented,
            },
        },
        bindings: scope.normal().map(package_sources).unwrap_or_default(),
    })
}

fn assignments(state: &ManagedState, layout: &LayoutConfig) -> Result<Vec<Placed>, Vec<FileError>> {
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

    for scope in scopes {
        let pinned = scope
            .normal()
            .is_some_and(|normal| !normal.pinned.is_empty());

        if !scope.state.packages.is_empty() || pinned {
            match packages_setting(scope, layout) {
                Ok(placed) => out.push(placed),
                Err(mut failed) => errors.append(&mut failed),
            }
        }

        for (name, option) in &scope.state.options {
            let path = scope.path(name.as_str());

            let rendered = match scope.specialisation {
                Some(Inherits { name: _, base }) => {
                    option.render_over(base.options.get(name), name.as_str())
                }
                None => option.render(name.as_str()),
            };

            match rendered {
                Ok(value) => out.push(Placed {
                    file: file_for(layout, &path),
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
