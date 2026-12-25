use std::path::Path;
use std::sync::Arc;

use drakeflake_edit::dotted;
use drakeflake_flake::EntryDefinition;
use drakeflake_plan::has_generated_header;
use drakeflake_render::{OptionName, render_attr_name};

use super::editor::{Location, locate};
use super::{EvalError, Hub, Mailboxes};

/// The entries of one option, with where the files of the flake set them.
#[derive(Debug, Clone, Default)]
pub struct EntryList {
    pub entries: Vec<Entry>,
    /// Names below an entry.
    pub required: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Entry {
    pub option: OptionName,
    pub label: String,
    /// Empty when only a module sets the entry.
    pub definitions: Vec<Definition>,
}

#[derive(Debug, Clone)]
pub struct Definition {
    pub location: Location,
    /// Names below the entry.
    pub paths: Vec<String>,
}

pub(super) fn load(
    hub: &Arc<Hub>,
    parent: OptionName,
    answer: impl FnOnce(&Mailboxes, OptionName, Result<EntryList, EvalError>) + Send + 'static,
) {
    let epoch = hub.session().target_epoch();

    hub.spawn_background("entries", move |hub, nix| {
        let result = hub.target().ok_or(EvalError::NoTarget).and_then(|target| {
            let cache = hub.caches().for_target(&target);
            let found = drakeflake_evaluate::entries_current(nix, &target, &cache, &parent)
                .inspect_err(|error| log::warn!("no entries of {parent}: {error}"))?;

            Ok(listed(&parent, found, target.local_dir().as_deref()))
        });

        hub.post_about_target(epoch, |mail| answer(mail, parent, result));
    });
}

fn listed(parent: &OptionName, found: drakeflake_flake::Entries, dir: Option<&Path>) -> EntryList {
    let drakeflake_flake::Entries {
        mut names,
        definitions,
        required,
    } = found;

    // The value can fail to evaluate while the files still name entries.
    names.extend(definitions.iter().map(|definition| definition.name.clone()));
    names.sort_unstable();
    names.dedup();

    let entries = names
        .into_iter()
        .map(|label| {
            let option = OptionName::from(format!("{parent}.{}", render_attr_name(&label)));

            let definitions = definitions
                .iter()
                .filter(|definition| definition.name == label)
                .filter_map(|definition| own(&option, definition, dir))
                .collect();

            Entry {
                option,
                label,
                definitions,
            }
        })
        .collect();

    EntryList {
        entries,
        required: required.iter().map(|path| dotted(path)).collect(),
    }
}

/// `None` for a file of `DrakeFlake`, whose settings the model of the changes knows.
fn own(
    option: &OptionName,
    definition: &EntryDefinition,
    dir: Option<&Path>,
) -> Option<Definition> {
    let location = locate(option, core::slice::from_ref(&definition.file), dir).pop()?;

    let generated =
        std::fs::read_to_string(&location.file).is_ok_and(|text| has_generated_header(&text));

    (!generated).then(|| Definition {
        location,
        paths: definition.paths.iter().map(|path| dotted(path)).collect(),
    })
}

#[cfg(test)]
mod tests;
