use core::cmp::Reverse;
use std::collections::BTreeSet;

use drakeflake_render::PackageAttr;
use drakeflake_store::{Package, PackageIndex};
use serde::Serialize;

use crate::package::ArgumentInfo;

/// Packages of different projects that are made to take the place of each other.
const REPLACEMENTS: [&[&str]; 17] = [
    &["openssl", "libressl", "boringssl", "aws-lc", "quictls"],
    &["libjpeg", "mozjpeg", "libjpeg_original"],
    &["zlib", "zlib-ng"],
    &["jdk", "temurin-bin", "zulu", "corretto21", "semeru-bin"],
    &["jre", "temurin-jre-bin"],
    &["mpi", "openmpi", "mpich", "mvapich"],
    &["blas", "openblas", "blis", "mkl"],
    &["lapack", "openblas", "mkl"],
    &["lua", "luajit"],
    &["python3", "pypy3"],
    &["udev", "eudev"],
    &["jemalloc", "mimalloc", "gperftools"],
    &["libGL", "mesa"],
    &["ninja", "samurai"],
    &["coreutils", "uutils-coreutils-noprefix"],
    &["imagemagick", "graphicsmagick"],
    &["redis", "valkey"],
];

const MAX_SUGGESTIONS: usize = 15;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Suggestion {
    pub attr: PackageAttr,
    pub version: String,
    pub description: String,
    pub current: bool,
    /// From another project, so more can differ.
    pub other_project: bool,
}

/// What could take the place of the package nixpkgs passes. Nobody has built it.
#[must_use = "only searches the index"]
pub fn suggestions(argument: &ArgumentInfo, index: &PackageIndex) -> Vec<Suggestion> {
    let Some(current) = &argument.attr else {
        return Vec::new();
    };

    if !argument.sets.is_empty() {
        return argument
            .sets
            .iter()
            .map(|attr| Suggestion {
                attr: attr.clone(),
                version: String::new(),
                description: String::new(),
                current: attr == current,
                other_project: false,
            })
            .collect();
    }

    let suggest = |package: &Package, other_project| Suggestion {
        attr: package.attr.clone(),
        version: package.version.clone(),
        description: package.description.clone(),
        current: package.attr == *current,
        other_project,
    };

    let mut found: Vec<Suggestion> = variants(current, index)
        .into_iter()
        .map(|package| suggest(package, false))
        .collect();

    // Only one name of each package is left in `found`, which may not be the one of the group.
    let is_found = |attr: &PackageAttr| {
        found
            .iter()
            .any(|known| letters(&known.attr) == letters(attr))
    };

    let others = REPLACEMENTS
        .iter()
        .filter(|group| group.iter().any(|name| is_found(&PackageAttr::from(*name))))
        .flat_map(|group| group.iter())
        .filter_map(|name| index.entry_by_attr(&PackageAttr::from(*name)))
        .filter(|package| !is_found(&package.attr))
        .map(|package| suggest(package, true))
        .collect::<Vec<_>>();

    found.extend(others);
    found
}

/// Versions and variants of one package share its description in nixpkgs, whatever their names are.
fn variants<'a>(current: &PackageAttr, index: &'a PackageIndex) -> Vec<&'a Package> {
    let Some(package) = index.entry_by_attr(current) else {
        return Vec::new();
    };

    let mut same: Vec<&Package> = index
        .iter()
        .filter(|other| {
            other.attr == package.attr
                || (!package.description.is_empty() && other.description == package.description)
        })
        .collect();

    let stem = |attr: &PackageAttr| -> String {
        attr.as_str()
            .chars()
            .take_while(char::is_ascii_alphabetic)
            .collect()
    };

    let own = stem(current);
    same.sort_by_cached_key(|other| {
        (
            other.attr != *current,
            stem(&other.attr) != own,
            Reverse(numbers(&other.version)),
            other.attr.clone(),
        )
    });

    // `perl` and `perl5` are one package with two names.
    let mut seen = BTreeSet::new();
    same.retain(|other| seen.insert((letters(&other.attr), other.version.as_str())));
    same.truncate(MAX_SUGGESTIONS);
    same
}

fn letters(attr: &PackageAttr) -> String {
    attr.as_str()
        .chars()
        .filter(char::is_ascii_alphabetic)
        .collect()
}

fn numbers(version: &str) -> Vec<u64> {
    version
        .split(|ch: char| !ch.is_ascii_digit())
        .filter_map(|part| part.parse().ok())
        .collect()
}

#[cfg(test)]
mod tests;
