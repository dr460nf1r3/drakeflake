use drakeflake_plan::{ManagedState, Origin};
use drakeflake_render::{NixValue, render_attr_name, render_string};
use drakeflake_validate::parse_package;

use crate::error::FileError;

const PINNED: &str = "pinned";
const PACKAGE_PREFIX: &str = "pkgs.";

/// The packages of other sources win over the same package from the system's nixpkgs.
pub fn pinned_packages(state: &ManagedState) -> Vec<Result<NixValue, FileError>> {
    state
        .pinned
        .iter()
        .map(|(attr, package)| {
            if !state.sources.contains_key(&package.from) {
                return Err(FileError::MissingSource(package.from.clone()));
            }

            let expression = parse_package(attr.as_str()).map_err(|source| FileError::Package {
                attr: attr.clone(),
                source,
            })?;

            let path = expression
                .strip_prefix(PACKAGE_PREFIX)
                .unwrap_or(&expression);

            Ok(NixValue::Raw(format!(
                "lib.hiPrio {PINNED}.{}.{path}",
                render_attr_name(&package.from.attr())
            )))
        })
        .collect()
}

/// Imported once per source, with the settings of the system's own nixpkgs, so unfree packages stay allowed.
pub fn package_sources(state: &ManagedState) -> Vec<String> {
    let imports: Vec<String> = state
        .sources
        .iter()
        .filter(|(origin, _)| **origin != Origin::Hardware)
        .map(|(origin, pin)| {
            format!(
                "    {} = import ({}) {{\n      inherit (pkgs.stdenv.hostPlatform) system;\n      inherit (pkgs) config;\n      overlays = [ ];\n    }};",
                render_attr_name(&origin.attr()),
                fetched(origin, pin, "    "),
            )
        })
        .collect();

    if imports.is_empty() {
        return Vec::new();
    }

    vec![format!("  {PINNED} = {{\n{}\n  }};", imports.join("\n"))]
}

/// The binding and the imports of the nixos-hardware modules.
pub fn hardware_modules(state: &ManagedState) -> Result<(Vec<String>, Vec<String>), FileError> {
    if state.modules.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }

    let origin = Origin::Hardware;
    let name = origin.attr();
    let pin = state
        .sources
        .get(&origin)
        .ok_or_else(|| FileError::MissingSource(origin.clone()))?;

    let binding = format!("  {name} = {};", fetched(&origin, pin, "  "));
    let imports = state
        .modules
        .iter()
        .map(|path| format!("({name} + {})", render_string(&format!("/{path}"))))
        .collect();

    Ok((vec![binding], imports))
}

fn fetched(origin: &Origin, pin: &drakeflake_plan::Pin, indent: &str) -> String {
    format!(
        "builtins.fetchTarball {{\n{indent}  url = {};\n{indent}  sha256 = {};\n{indent}}}",
        render_string(&origin.archive(&pin.rev)),
        render_string(pin.hash.as_str()),
    )
}
