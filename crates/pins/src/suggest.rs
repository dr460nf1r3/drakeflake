use drakeflake_render::PackageAttr;
use drakeflake_validate::parse_package;

const BY_NAME: &str = "pkgs/by-name/";
/// First words of titles that name a part of nixpkgs and no package.
const NOT_PACKAGES: [&str; 8] = [
    "treewide",
    "maintainers",
    "lib",
    "doc",
    "docs",
    "ci",
    "nixos",
    "workflows",
];

/// The packages a pull request changes, from its files and then from its title (`firefox: 1.0 -> 1.1`).
#[must_use = "only reads the names"]
pub fn suggested_packages(files: &[String], title: &str) -> Vec<PackageAttr> {
    let by_name = files
        .iter()
        .filter_map(|file| file.strip_prefix(BY_NAME)?.split('/').nth(1));

    let untagged = title
        .strip_prefix('[')
        .and_then(|rest| rest.split_once(']'))
        .map_or(title, |(_, rest)| rest);

    let named = untagged
        .split_once(": ")
        .into_iter()
        .flat_map(|(names, _)| names.split(','))
        .map(str::trim)
        .filter(|name| !NOT_PACKAGES.contains(name));

    let mut found: Vec<PackageAttr> = Vec::new();

    for name in by_name.chain(named) {
        if parse_package(name).is_ok() && !found.iter().any(|attr| attr == name) {
            found.push(name.into());
        }
    }

    found
}

#[cfg(test)]
mod tests;
