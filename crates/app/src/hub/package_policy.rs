//! Why nixpkgs will not build a staged package, and whether DrakeFlake can allow it.

use std::collections::BTreeSet;
use std::path::Path;

use drakeflake_flake::{FlakeError, Nix, PackagePolicy, Target, Verdict};
use drakeflake_plan::has_generated_header;
use drakeflake_render::{PackageAttr, render_string};
use drakeflake_state::ManagedState;
use serde::Serialize;

use super::job::Job;
use super::upgrade::package_name;
use super::{PackagesMsg, editor};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Unfree,
    Insecure,
    Broken,
}

/// Why the file of DrakeFlake cannot hold the exception.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Cause {
    /// The flake creates the package set itself.
    Pkgs,
    /// Another file already defines the setting, and nixpkgs would keep only one of the two.
    Defined,
    /// Another definition has a priority.
    Priority,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ByHand {
    pub cause: Cause,
    pub files: Vec<String>,
    /// What belongs there.
    pub line: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Problem {
    pub attr: PackageAttr,
    pub kind: Kind,
    /// As nixpkgs lists it: without the version for an unfree package.
    pub name: String,
    /// Unfree packages that are refused with this one.
    pub also: Vec<String>,
    pub vulnerabilities: Vec<String>,
    pub mergeable: bool,
    /// No other file says that unfree packages stay forbidden.
    pub every: bool,
    pub by_hand: Option<ByHand>,
}

impl Problem {
    #[must_use = "only compares the names"]
    pub fn is_solved(&self, plan: &ManagedState) -> bool {
        match self.kind {
            Kind::Unfree => {
                let allowed: BTreeSet<&str> = plan.unfree_names().collect();

                plan.allows_every_unfree()
                    || core::iter::once(&self.name)
                        .chain(&self.also)
                        .all(|name| allowed.contains(name.as_str()))
            }
            Kind::Insecure => plan.permitted_insecure.contains(&self.name),
            Kind::Broken => false,
        }
    }
}

/// The definitions outside of the files of DrakeFlake.
struct Others {
    pkgs: Option<Vec<String>>,
    overridden: bool,
    mergeable: bool,
    unfree: Vec<String>,
    unfree_predicate: Vec<String>,
    insecure: Vec<String>,
    insecure_predicate: Vec<String>,
}

impl Others {
    fn of(policy: &PackagePolicy, flake_dir: Option<&Path>) -> Self {
        let source = policy.source;
        let own_pkgs = source.given || source.read_only || source.special;
        let defined = &policy.defined_in;
        let shown = |files: &[String]| files_of_the_user(files, flake_dir);

        Self {
            pkgs: own_pkgs.then(|| shown(&policy.pkgs_files)),
            overridden: policy.overridden,
            mergeable: policy.list_merges,
            unfree: shown(&defined.allow_unfree),
            unfree_predicate: shown(&defined.allow_unfree_predicate),
            insecure: shown(&defined.permitted_insecure_packages),
            insecure_predicate: shown(&defined.allow_insecure_predicate),
        }
    }

    fn problems_of(&self, attr: &PackageAttr, verdict: Verdict) -> Vec<Problem> {
        let problem = |kind, name: &str, vulnerabilities, by_hand| Problem {
            attr: attr.clone(),
            kind,
            name: name.to_owned(),
            also: Vec::new(),
            vulnerabilities,
            mergeable: self.mergeable,
            every: self.unfree.is_empty(),
            by_hand,
        };

        let mut found = Vec::new();

        if verdict.unfree {
            let names = core::iter::once(&verdict.pname).chain(&verdict.also);
            let by_hand = self.unfree_by_hand(names.map(String::as_str));

            found.push(Problem {
                also: verdict.also,
                ..problem(Kind::Unfree, &verdict.pname, Vec::new(), by_hand)
            });
        }

        if verdict.insecure {
            let by_hand = self.insecure_by_hand(&verdict.name);
            let known = verdict.vulnerabilities;
            found.push(problem(Kind::Insecure, &verdict.name, known, by_hand));
        }

        if verdict.broken {
            found.push(problem(Kind::Broken, &verdict.name, Vec::new(), None));
        }

        found
    }

    fn unfree_by_hand<'a>(&self, names: impl Iterator<Item = &'a str>) -> Option<ByHand> {
        let names = names.map(render_string).collect::<Vec<_>>().join(" ");
        let test = format!("builtins.elem (lib.getName pkg) [ {names} ]");

        let line = if self.mergeable {
            format!("allowUnfreePackages = [ {names} ];")
        } else {
            format!("allowUnfreePredicate = pkg: {test};")
        };

        self.out_of_reach(line)
            .or_else(|| defined(&self.unfree_predicate, test))
    }

    fn insecure_by_hand(&self, name: &str) -> Option<ByHand> {
        let name = render_string(name);

        let (files, line) = if self.insecure_predicate.is_empty() {
            (&self.insecure, name.clone())
        } else {
            (
                &self.insecure_predicate,
                format!(
                    "builtins.elem \"${{lib.getName pkg}}-${{lib.getVersion pkg}}\" [ {name} ]"
                ),
            )
        };

        self.out_of_reach(format!("permittedInsecurePackages = [ {name} ];"))
            .or_else(|| defined(files, line))
    }

    /// `line` belongs into the settings of nixpkgs, where the generated file has no say.
    fn out_of_reach(&self, line: String) -> Option<ByHand> {
        if let Some(files) = &self.pkgs {
            return Some(ByHand {
                cause: Cause::Pkgs,
                files: files.clone(),
                line: format!("config.{line}"),
            });
        }

        self.overridden.then(|| ByHand {
            cause: Cause::Priority,
            files: Vec::new(),
            line,
        })
    }
}

pub(super) fn answer(job: &Job, asked: Vec<Vec<PackageAttr>>) {
    let wanted: BTreeSet<PackageAttr> = asked.into_iter().flatten().collect();
    let wanted: Vec<PackageAttr> = wanted.into_iter().collect();

    let Some(target) = job.target.as_ref().filter(|_| !wanted.is_empty()) else {
        return;
    };

    match problems_of(&job.nix, target, &wanted) {
        Ok(found) => {
            job.post(|mail| mail.packages.post(PackagesMsg::Problems(wanted, found)));
        }
        Err(error) if error.is_cancelled() => {}
        Err(error) => job.post(|_| {
            job.hub.log_warn(format!(
                "Could not check whether nixpkgs builds the staged packages: {error}"
            ));
        }),
    }
}

pub(super) fn problems_of(
    nix: &Nix,
    target: &Target,
    attrs: &[PackageAttr],
) -> Result<Vec<Problem>, FlakeError> {
    let policy = drakeflake_flake::package_policy(nix, target, attrs)?;
    Ok(problems(policy, target.local_dir().as_deref()))
}

/// Why nixpkgs refuses `name`, which the plan has as one of `attrs`. A package that only a module
/// asks for is tried under its own name.
pub(super) fn problem_of(
    nix: &Nix,
    target: &Target,
    attrs: &[PackageAttr],
    name: &str,
) -> Option<Problem> {
    let pname = package_name(name);

    let wanted = match attrs {
        [] => vec![PackageAttr::from(pname.as_str())],
        [..] => attrs.to_vec(),
    };

    problems_of(nix, target, &wanted)
        .inspect_err(|error| log::debug!("no way to allow {name}: {error}"))
        .ok()?
        .into_iter()
        .find(|problem| problem.kind != Kind::Broken && [name, &pname].contains(&&*problem.name))
}

fn problems(policy: PackagePolicy, flake_dir: Option<&Path>) -> Vec<Problem> {
    let others = Others::of(&policy, flake_dir);

    policy
        .packages
        .into_iter()
        .filter_map(|(attr, verdict)| Some((attr, verdict?)))
        .flat_map(|(attr, verdict)| others.problems_of(&attr, verdict))
        .collect()
}

fn defined(files: &[String], line: String) -> Option<ByHand> {
    (!files.is_empty()).then(|| ByHand {
        cause: Cause::Defined,
        files: files.to_vec(),
        line,
    })
}

/// Paths as the user knows them, without the generated files.
fn files_of_the_user(files: &[String], flake_dir: Option<&Path>) -> Vec<String> {
    let option = "nixpkgs.config".into();

    editor::locate(&option, files, flake_dir)
        .into_iter()
        .filter(|found| {
            !std::fs::read_to_string(&found.file).is_ok_and(|text| has_generated_header(&text))
        })
        .map(|found| found.display)
        .collect()
}

#[cfg(test)]
mod tests;
