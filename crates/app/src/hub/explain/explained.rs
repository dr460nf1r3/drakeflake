use std::path::Path;

use drakeflake_explain::{Cause, Problem, Refusal, UnitScope, option_problem, quoted_option};
use drakeflake_render::PackageAttr;
use drakeflake_state::ManagedState;
use serde::Serialize;

use super::Surroundings;
use super::places::{definitions, lines_with, location};
use crate::hub::cleanup::space_at;
use crate::hub::editor::Location;
use crate::hub::upgrade::package_name;
use crate::hub::{NIX_STORE, package_policy};

/// The facts of one cause. A field that its key does not need stays empty.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Explained {
    pub key: &'static str,
    /// What the error is about: a variable, an attribute, an option, a package, a host or a file.
    pub name: String,
    /// The expected type, the licence or the words of the parser.
    pub detail: String,
    /// The options staged since the last build, the packages that collide or the units.
    pub names: Vec<String>,
    pub places: Vec<Location>,
    pub lines: Vec<String>,
    /// Staged and saved packages that the error is about.
    pub packages: Vec<PackageAttr>,
    pub in_packages: bool,
    pub derivation: String,
    pub specified: String,
    pub got: String,
    pub status: Option<u16>,
    pub free_bytes: Option<u64>,
    pub of_user: bool,
    /// The file is the one that DrakeFlake writes.
    pub managed: bool,
    pub problem: Option<package_policy::Problem>,
    /// The rebuild mode or `load`, empty when nothing can be tried again.
    pub retry: String,
}

impl Explained {
    pub(super) fn new(cause: Cause, around: &Surroundings<'_>) -> Self {
        let empty = Self {
            key: cause.key(),
            ..Self::default()
        };

        empty
            .with_language(&cause, around)
            .with_options(&cause, around)
            .with_packages(&cause, around)
            .with_machine(cause, around)
    }

    fn with_language(mut self, cause: &Cause, around: &Surroundings<'_>) -> Self {
        let place = if let Cause::UndefinedVariable { name, at } = cause {
            self.name.clone_from(name);
            at
        } else if let Cause::Syntax { message, at } = cause {
            self.detail.clone_from(message);
            at
        } else if let Cause::MissingAttribute {
            name,
            in_packages,
            at,
        } = cause
        {
            self.name.clone_from(name);
            self.in_packages = *in_packages;
            at
        } else if let Cause::Recursion { at } = cause {
            at
        } else {
            return self;
        };

        self.places = place
            .iter()
            .filter_map(|place| location(place, around.flake_dir.as_deref()))
            .collect();

        self
    }

    fn with_options(mut self, cause: &Cause, around: &Surroundings<'_>) -> Self {
        let (name, files) =
            if let Cause::UnknownOption { name, files } | Cause::Conflict { name, files } = cause {
                (name.clone(), files.clone())
            } else if let Cause::WrongType {
                name,
                expected,
                files,
            } = cause
            {
                self.detail.clone_from(expected);
                (name.clone(), files.clone())
            } else if let Cause::NoValue { name } = cause {
                (name.clone(), Vec::new())
            } else if let Cause::Assertion { failed } = cause {
                self.lines.clone_from(failed);
                let first = failed.first().map_or("", String::as_str);

                match option_problem(first) {
                    Some((
                        Problem::Option {
                            name,
                            files,
                            fix: _,
                        },
                        _,
                    )) => (name, files),
                    Some((Problem::Other, _)) | None => {
                        (quoted_option(first).unwrap_or_default(), Vec::new())
                    }
                }
            } else {
                return self;
            };

        self.places = definitions(name.as_str(), files, around.flake_dir.as_deref());
        self.name = name.to_string();
        self
    }

    fn with_packages(mut self, cause: &Cause, around: &Surroundings<'_>) -> Self {
        let names = if let Cause::Refused { package, refusal } = cause {
            match refusal {
                Refusal::Unfree(licence) => self.detail.clone_from(licence),
                Refusal::Insecure(issues) => self.lines.clone_from(issues),
            }

            vec![package.clone()]
        } else if let Cause::Broken { package } = cause {
            vec![package.clone()]
        } else if let Cause::BuilderFailed { derivation, log } = cause {
            self.derivation.clone_from(derivation);
            self.lines.clone_from(log);
            vec![store_name(derivation)]
        } else if let Cause::HashMismatch {
            derivation,
            specified,
            got,
        } = cause
        {
            self.places = lines_with(specified, around);
            self.specified.clone_from(specified);
            self.got.clone_from(got);
            vec![store_name(derivation)]
        } else if let Cause::Collision { paths } = cause {
            self.lines.clone_from(paths);
            paths.iter().map(|path| store_name(path)).collect()
        } else {
            return self;
        };

        self.packages = names
            .iter()
            .filter_map(|name| package_in(&around.plan, name))
            .collect();

        self.packages.dedup();
        self.name = names.first().cloned().unwrap_or_default();
        self.names = names;
        self
    }

    fn with_machine(mut self, cause: Cause, around: &Surroundings<'_>) -> Self {
        if let Cause::Unknown { lines } = cause {
            self.lines = lines;
        } else if let Cause::Network { host, status } = cause {
            self.name = host;
            self.status = status;
        } else if let Cause::UnitsFailed { units, scope } = cause {
            self.names = units;
            self.of_user = scope == UnitScope::User;
        } else if let Cause::Untracked { file } = cause {
            self.managed = around.managed_file.as_deref() == Some(Path::new(&file));
            self.name = file;
        } else {
            self.free_bytes = (cause == Cause::DiskFull)
                .then(|| space_at(NIX_STORE))
                .flatten()
                .map(|space| space.free);
        }

        self
    }
}

/// `/nix/store/<hash>-name-1.0/bin/x` and `/nix/store/<hash>-name-1.0.drv` as `name-1.0`.
fn store_name(path: &str) -> String {
    path.strip_prefix(NIX_STORE)
        .and_then(|rest| rest.trim_start_matches('/').split('/').next())
        .and_then(|name| name.split_once('-'))
        .map_or(path, |(_, name)| name.trim_end_matches(".drv"))
        .to_owned()
}

/// Only what DrakeFlake manages is known by its attribute. Any other package stays a name.
fn package_in(plan: &ManagedState, name: &str) -> Option<PackageAttr> {
    let name = package_name(name);

    plan.every_package()
        .find(|attr| attr.as_str().rsplit('.').next() == Some(&name))
        .cloned()
}
