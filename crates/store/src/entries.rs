//! Options of named entries. The documentation writes `users.users.<name>.shell` for the shell of every user.

use drakeflake_render::attr_separators;

use crate::tree::segments;
use crate::{OptionDecl, OptionIndex};

/// An option that each entry of another option has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryField<'a> {
    pub option: &'a OptionDecl,
    /// The name below the entry.
    pub path: &'a str,
}

impl OptionIndex {
    /// The option itself, or the one that documents it for every entry.
    #[must_use = "the lookup has no other effect"]
    pub fn described(&self, name: &str) -> Option<&OptionDecl> {
        self.get(name).or_else(|| self.get(&self.documented(name)?))
    }

    /// `users.users.<name>.shell` for `users.users.alice.shell`, and `users.users.<name>` for `users.users.alice`.
    #[must_use = "the lookup has no other effect"]
    pub fn documented(&self, name: &str) -> Option<String> {
        let mut known = String::new();
        let mut entry = false;

        for part in segments(name) {
            let literal = join(&known, part);

            known = if self.exists(&literal) {
                literal
            } else {
                entry = true;
                join(
                    &known,
                    self.placeholder(&known).filter(|_| !part.is_empty())?,
                )
            };
        }

        entry.then_some(known)
    }

    /// Whether `name` is one entry, such as `users.users.alice`.
    #[must_use = "the lookup has no other effect"]
    pub fn is_entry(&self, name: &str) -> bool {
        self.documented(name).is_some_and(|known| {
            segments(&known)
                .last()
                .is_some_and(|part| is_placeholder(part))
        })
    }

    /// The innermost option that holds entries and leads to `name`, which can be that option itself.
    #[must_use = "the lookup has no other effect"]
    pub fn entry_parent<'a>(&self, name: &'a str) -> Option<&'a str> {
        let concrete = attr_separators(name)
            .find_map(|dot| {
                let (before, after) = (name.get(..dot)?, name.get(dot + 1..)?);
                is_placeholder(segments(after).first()?).then_some(before)
            })
            .unwrap_or(name);

        attr_separators(concrete)
            .chain([concrete.len()])
            .filter_map(|end| concrete.get(..end))
            .filter(|parent| self.holds_entries(parent))
            .last()
    }

    #[must_use = "the lookup has no other effect"]
    pub fn holds_entries(&self, name: &str) -> bool {
        self.entry_fields(name).next().is_some()
    }

    /// The options of each entry of `parent`, without those of lists and entries further down.
    pub fn entry_fields(&self, parent: &str) -> impl Iterator<Item = EntryField<'_>> {
        let prefix = self.described(parent).and_then(|parent| {
            let parent = parent.name.as_str();
            Some(format!("{parent}.{}.", self.placeholder(parent)?))
        });

        let start = prefix.as_ref().map_or(0, String::len);

        prefix
            .map_or(&[][..], |prefix| self.below(&prefix))
            .iter()
            .filter_map(move |option| {
                let path = option.name.as_str().get(start..)?;
                let nested = segments(path)
                    .iter()
                    .any(|part| *part == "*" || is_placeholder(part));

                (!nested && !option.read_only).then_some(EntryField { option, path })
            })
    }

    /// The options of an entry whose name starts with `typed`, each with the name it has in that entry.
    pub fn completions<'a>(
        &'a self,
        typed: &'a str,
    ) -> impl Iterator<Item = (String, &'a OptionDecl)> {
        let (entry, known) = attr_separators(typed)
            .last()
            .and_then(|dot| typed.get(..dot))
            .and_then(|entry| Some((entry, self.documented(entry)?)))
            .unwrap_or_default();

        let prefix = known + typed.get(entry.len()..).unwrap_or_default();
        let start = prefix.len() - (typed.len() - entry.len());

        let options = if entry.is_empty() {
            &[]
        } else {
            self.below(&prefix)
        };

        options.iter().filter_map(move |option| {
            let rest = option.name.as_str().get(start..)?;

            (!rest.contains(['<', '*'])).then(|| (format!("{entry}{rest}"), option))
        })
    }

    fn exists(&self, name: &str) -> bool {
        self.get(name).is_some() || !self.below(&format!("{name}.")).is_empty()
    }

    /// What stands for the name of an entry of `parent`, mostly `<name>`.
    fn placeholder(&self, parent: &str) -> Option<&str> {
        let first = self.below(&format!("{parent}.<")).first()?;
        let rest = first.name.as_str().get(parent.len() + 1..)?;

        segments(rest)
            .first()
            .copied()
            .filter(|part| is_placeholder(part))
    }
}

/// A real entry of that name is in quotes.
fn is_placeholder(part: &str) -> bool {
    part.starts_with('<') && part.ends_with('>') && part != "<function body>"
}

fn join(known: &str, part: &str) -> String {
    if known.is_empty() {
        part.to_owned()
    } else {
        format!("{known}.{part}")
    }
}

#[cfg(test)]
mod tests;
