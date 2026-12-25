use drakeflake_render::{NixValue, OptionName, PackageAttr, split_option_name};
use drakeflake_validate::attr_name;
use rnix::ast;
use rowan::ast::AstNode as _;

use crate::definition::{Definition, definition};
use crate::entry::{count_in_entry, remove_entry, set_in_entry};
use crate::error::EditError;
use crate::expression::{rewrite, stands_alone, written};
use crate::insert::insert;
use crate::list::{Removed, add_package, remove_package};
use crate::overwrite::{Around, overwrite};
use crate::references::uses;
use crate::remove::remove;
use crate::rename::rename;
use crate::replace::{current, replace};
use crate::sites::{dotted, names_of, parsed, sites};

const HOME_MANAGER: &str = "home-manager";
/// Neither NixOS nor nix-darwin has these options.
const ONLY_IN_HOME_MANAGER: [&str; 2] = ["home", "programs.home-manager"];

/// Who imports a file, which decides what a name in it stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportedBy {
    /// `programs.git.enable` is the option of the system, never the one of a Home Manager user.
    System,
    /// A Home Manager user, whose modules leave out `home-manager.users.<user>`.
    HomeManager,
    /// Its text has to tell, or a Home Manager option that leaves out the user is refused.
    Unknown,
}

/// The text of a file. Every option goes by its full name, however the file writes it.
#[derive(Debug, Clone, Copy)]
pub struct Module<'a> {
    text: &'a str,
    imported_by: ImportedBy,
}

impl<'a> Module<'a> {
    #[must_use = "only holds the text"]
    pub const fn new(text: &'a str, imported_by: ImportedBy) -> Self {
        Self { text, imported_by }
    }

    #[must_use = "only reads the text"]
    pub fn sets(&self, option: &OptionName) -> bool {
        self.check_sets(option).is_ok()
    }

    pub fn check_sets(&self, option: &OptionName) -> Result<(), EditError> {
        self.name_of(option).map(drop)
    }

    /// Whether `name`, which the file sets, is `option` there.
    #[must_use = "only reads the text"]
    pub fn stands_for(&self, name: &OptionName, option: &OptionName) -> bool {
        name == option
            || (below_user(option).is_some_and(|(_, short)| short == *name)
                && self.name_of(option).is_ok_and(|own| own == *name))
    }

    /// The plain value that the file sets `option` to.
    pub fn current(&self, option: &OptionName) -> Result<NixValue, EditError> {
        current(self.text, &self.name_of(option)?)
    }

    /// The whole value of `option`, as the file has it.
    pub fn written(&self, option: &OptionName) -> Result<String, EditError> {
        written(self.text, &self.name_of(option)?)
    }

    /// Refuses a value that means something else outside of this file.
    pub fn definition(&self, option: &OptionName) -> Result<Definition, EditError> {
        let name = self.name_of(option)?;
        let found = definition(self.text, &name)?;
        check_config(&name, option, &found.expression)?;
        Ok(found)
    }

    /// Whether `new` has the same value outside of the file, where only the module arguments exist.
    #[must_use = "only reads the texts"]
    pub fn stands_alone(&self, option: &OptionName, new: &str) -> bool {
        // The names of a Home Manager module are not the ones of the system.
        self.name_of(option)
            .is_ok_and(|name| name == *option && stands_alone(self.text, &name, new))
    }

    /// `value` takes the place of the plain old one, inside of a `lib.mkDefault`, `lib.mkForce` or `lib.mkOverride`.
    pub fn replace(&self, option: &OptionName, value: &str) -> Result<String, EditError> {
        replace(self.text, &self.name_of(option)?, value)
    }

    /// Unlike `replace`, the old value can be an expression.
    pub fn overwrite(
        &self,
        option: &OptionName,
        value: &str,
        around: Around,
    ) -> Result<String, EditError> {
        let name = self.name_of(option)?;
        check_config(&name, option, value)?;
        overwrite(self.text, &name, value, around)
    }

    /// `new` takes the place of the whole value, exactly as it is.
    pub fn rewrite(&self, option: &OptionName, new: &str) -> Result<String, EditError> {
        rewrite(self.text, &self.name_of(option)?, new)
    }

    /// Writes the full name, which only a file of the system can take.
    pub fn insert(&self, option: &OptionName, value: &str) -> Result<String, EditError> {
        self.check_of_system()?;
        insert(self.text, option, value)
    }

    pub fn remove(&self, option: &OptionName) -> Result<String, EditError> {
        parsed(self.text)?;
        remove(self.text, &self.name_of(option)?)
    }

    pub fn rename(&self, from: &OptionName, to: &OptionName) -> Result<String, EditError> {
        let own = self.name_of(from)?;

        if own == *from {
            return rename(self.text, from, to);
        }

        match (below_user(from), below_user(to)) {
            (Some((user, _)), Some((other, to))) if user == other => rename(self.text, &own, &to),
            _ => Err(EditError::NoSharedSet),
        }
    }

    /// How many options the file sets in `entry`.
    #[must_use = "only reads the text"]
    pub fn count_in_entry(&self, entry: &OptionName) -> usize {
        self.name_of(entry)
            .map_or(0, |name| count_in_entry(self.text, &name))
    }

    /// Sets each option of `entry` next to what the file sets there already.
    ///
    /// An error comes with the option that caused it, as the file names it.
    pub fn set_in_entry(
        &self,
        entry: &OptionName,
        values: &[(OptionName, String)],
    ) -> Result<String, (OptionName, EditError)> {
        let name = self
            .name_of(entry)
            .map_err(|error| (entry.clone(), error))?;

        if name == *entry {
            return set_in_entry(self.text, entry, values);
        }

        let values: Vec<_> = values
            .iter()
            .map(|(option, value)| {
                let (_, short) =
                    below_user(option).ok_or_else(|| (option.clone(), EditError::NotFound))?;

                Ok((short, value.clone()))
            })
            .collect::<Result<_, _>>()?;

        set_in_entry(self.text, &name, &values)
    }

    pub fn remove_entry(&self, entry: &OptionName) -> Result<String, EditError> {
        remove_entry(self.text, &self.name_of(entry)?)
    }

    /// A new list goes by the full name.
    pub fn add_package(
        &self,
        option: &OptionName,
        package: &PackageAttr,
    ) -> Result<String, EditError> {
        match self.name_of(option) {
            Ok(name) => add_package(self.text, &name, package),
            Err(EditError::NotFound) => {
                self.check_of_system()?;
                add_package(self.text, option, package)
            }
            Err(error) => Err(error),
        }
    }

    pub fn remove_package(
        &self,
        option: &OptionName,
        package: &PackageAttr,
    ) -> Result<Removed, EditError> {
        remove_package(self.text, &self.name_of(option)?, package)
    }

    fn check_of_system(&self) -> Result<(), EditError> {
        let of_user = match self.imported_by {
            ImportedBy::System => false,
            ImportedBy::HomeManager => true,
            ImportedBy::Unknown => parsed(self.text)
                .is_ok_and(|root| !names_home_manager(&root) && is_home_module(&root)),
        };

        if of_user {
            Err(EditError::HomeModule)
        } else {
            Ok(())
        }
    }

    fn name_of(&self, option: &OptionName) -> Result<OptionName, EditError> {
        let root = parsed(self.text).ok().ok_or(EditError::NotFound)?;
        let is_set = |name: &OptionName| !sites(&root, name).is_empty();

        if is_set(option) {
            return Ok(option.clone());
        }

        let short = below_user(option)
            .map(|(_, short)| short)
            .filter(is_set)
            .ok_or(EditError::NotFound)?;

        match self.imported_by {
            ImportedBy::System => Err(EditError::NotFound),
            // Whoever says so can miss that the system imports the file too.
            ImportedBy::HomeManager if is_set(&HOME_MANAGER.into()) => Err(EditError::NotFound),
            ImportedBy::HomeManager => Ok(short),
            ImportedBy::Unknown if names_home_manager(&root) => Err(EditError::NotFound),
            ImportedBy::Unknown if is_home_module(&root) => Ok(short),
            ImportedBy::Unknown => Err(EditError::Owner),
        }
    }
}

fn is_home_module(root: &ast::Root) -> bool {
    ONLY_IN_HOME_MANAGER
        .iter()
        .any(|&own| !sites(root, &own.into()).is_empty())
}

/// The user of a Home Manager option, and its name in a module of that user.
fn below_user(option: &OptionName) -> Option<(String, OptionName)> {
    match split_option_name(option.as_str()).as_slice() {
        [area, users, user, rest @ ..]
            if area == HOME_MANAGER && users == "users" && !rest.is_empty() =>
        {
            Some((user.clone(), dotted(rest).into()))
        }
        _ => None,
    }
}

/// A module of Home Manager has a `config` of its own.
fn check_config(name: &OptionName, option: &OptionName, value: &str) -> Result<(), EditError> {
    if name != option && uses(value, "config") {
        Err(EditError::OtherConfig)
    } else {
        Ok(())
    }
}

/// `programs.home-manager` is an option of Home Manager itself.
fn names_home_manager(root: &ast::Root) -> bool {
    let mut paths = root.syntax().descendants().filter_map(ast::Attrpath::cast);

    paths.any(|path| {
        let names: Vec<Option<String>> = path.attrs().map(|attr| attr_name(&attr)).collect();

        let Some(at) = names
            .iter()
            .position(|name| name.as_deref() == Some(HOME_MANAGER))
        else {
            return false;
        };

        let above = at.checked_sub(1).map_or_else(
            || {
                let outer = path.syntax().ancestors().skip(2);

                outer
                    .filter_map(ast::AttrpathValue::cast)
                    .find_map(|binding| names_of(&binding)?.pop())
            },
            |at| names.get(at).cloned().flatten(),
        );

        above.as_deref() != Some("programs")
    })
}

#[cfg(test)]
mod tests;
