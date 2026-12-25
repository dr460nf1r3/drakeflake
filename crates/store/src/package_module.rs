//! The module that sets a package up, for a page that offers it in place of the bare package.

use drakeflake_render::split_option_name;

use crate::additions::{ENABLE, split_last};
use crate::options::{OptionDecl, OptionIndex};

const PACKAGE: &str = ".package";
const GROUPS: [&str; 2] = ["programs", "services"];

impl OptionIndex {
    /// The `enable` option of the module, for options below `prefix`.
    ///
    /// A `package` option that defaults to the package proves the match. Without one only the same
    /// name counts, and several modules for a package that is named like none of them are no match.
    #[must_use = "the lookup has no other effect"]
    pub fn module_of(&self, prefix: &str, attr: &str) -> Option<&OptionDecl> {
        let attr = split_option_name(attr);

        let named = GROUPS.iter().find_map(|group| {
            let [name] = attr.as_slice() else {
                return None;
            };

            let module = format!("{prefix}{group}.{name}");
            let enable = self.get(&format!("{module}{ENABLE}"))?;

            self.get(&format!("{module}{PACKAGE}"))
                .is_none_or(|package| is_default(package, &attr))
                .then_some(enable)
        });

        named.or_else(|| {
            let mut proven = self
                .iter()
                .filter(|entry| is_default(entry, &attr))
                .filter_map(|entry| {
                    let module = entry.name.as_str().strip_suffix(PACKAGE)?;
                    let (group, _) = split_last(module.strip_prefix(prefix)?)?;

                    GROUPS
                        .contains(&group)
                        .then(|| self.get(&format!("{module}{ENABLE}")))?
                });

            proven.next().filter(|_| proven.next().is_none())
        })
    }
}

fn is_default(option: &OptionDecl, attr: &[String]) -> bool {
    option
        .default_text
        .as_deref()
        .and_then(|text| text.trim().strip_prefix("pkgs."))
        .is_some_and(|default| split_option_name(default) == attr)
}

#[cfg(test)]
mod tests;
