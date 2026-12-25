use drakeflake_state::ModulePath;

/// A module of nixos-hardware by the name its `flake.nix` exports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module {
    pub name: String,
    pub path: ModulePath,
}

/// The modules in the `flake.nix` of nixos-hardware. Deprecated names and names that throw have another form there.
#[must_use = "only reads the text"]
pub fn modules(flake_nix: &str) -> Vec<Module> {
    flake_nix
        .lines()
        .filter_map(|line| {
            let (name, value) = line.trim().split_once(" = import ./")?;
            let path = value.strip_suffix(';')?.parse().ok()?;

            Some(Module {
                name: name.trim_matches('"').to_owned(),
                path,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests;
