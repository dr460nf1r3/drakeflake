/// The outputs nixpkgs splits packages into. The main output has no suffix.
const OUTPUTS: [&str; 14] = [
    "bin", "data", "debug", "dev", "doc", "getent", "info", "lib", "libgcc", "man", "modules",
    "py", "static", "terminfo",
];

/// The parts of `<hash>-<name>-<version>-<output>`. Missing parts are empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreName {
    pub name: String,
    pub version: String,
    pub output: String,
}

impl StoreName {
    #[must_use = "only reads the name"]
    pub fn of(path: &str) -> Self {
        let full = file_name(path);

        // The rule of `builtins.parseDrvName`: the version starts after the first dash without a letter.
        let (name, version) = full
            .match_indices('-')
            .find_map(|(at, _)| {
                let (name, rest) = full.split_at_checked(at)?;
                let version = rest.strip_prefix('-')?;

                version
                    .starts_with(|next: char| !next.is_alphabetic())
                    .then_some((name, version))
            })
            .unwrap_or((full, ""));

        let (version, output) = version
            .rsplit_once('-')
            .filter(|(_, output)| OUTPUTS.contains(output))
            .unwrap_or((version, ""));

        Self {
            name: name.to_owned(),
            version: version.to_owned(),
            output: output.to_owned(),
        }
    }

    #[must_use = "only builds the text"]
    pub fn label(&self) -> String {
        format!("{} {}", self.name, self.version)
            .trim_end()
            .to_owned()
    }

    #[must_use = "only looks at the name"]
    pub const fn is_versioned(&self) -> bool {
        !self.version.is_empty()
    }

    /// The version without a suffix such as `-wrapped` or `_fish-completions`, which names another part of the same package.
    pub(crate) fn release(&self) -> &str {
        let end = self.version.match_indices(['-', '_']).find(|(at, _)| {
            self.version.get(at + 1..).is_some_and(|suffix| {
                suffix.starts_with(char::is_alphabetic) && !suffix.starts_with("unstable")
            })
        });

        end.and_then(|(at, _)| self.version.get(..at))
            .unwrap_or(&self.version)
    }
}

/// The part after the hash.
pub fn file_name(path: &str) -> &str {
    let base = path.rsplit('/').next().unwrap_or(path);

    base.split_once('-').map_or(base, |(_, name)| name)
}

#[cfg(test)]
mod tests;
