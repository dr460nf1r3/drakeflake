use std::collections::BTreeSet;

use drakeflake_render::{PackageAttr, UserName};
use drakeflake_state::{InputMode, ManagedState};

use crate::items::{items, separator};
use crate::memory::Record;

/// Takes out what the record put in, unless it was changed since or one of the `others` uses it too.
pub fn release<'a>(
    then: &mut ManagedState,
    record: &Record,
    others: impl Iterator<Item = &'a Record>,
) {
    let others: Vec<&Record> = others.collect();

    for (name, used) in record.settings.iter().filter(|(_, used)| used.staged) {
        let Some(option) = then
            .options
            .get_mut(name)
            .filter(|option| option.mode == used.mode)
        else {
            continue;
        };

        let shared = || others.iter().filter_map(|other| other.settings.get(name));

        let separator = separator(&option.type_name).filter(|_| used.mode == InputMode::Typed);

        let left = match separator {
            Some(separator) => {
                let own = items(&used.input, separator);
                let needed: BTreeSet<&str> = shared()
                    .flat_map(|other| items(&other.input, separator))
                    .collect();

                items(&option.input, separator)
                    .into_iter()
                    .filter(|item| !own.contains(item) || needed.contains(item))
                    .collect::<Vec<_>>()
                    .join(&separator.to_string())
            }
            None if option.input == used.input && shared().next().is_none() => String::new(),
            None => continue,
        };

        if left.is_empty() {
            then.options.remove(name);
        } else {
            option.input = left;
        }
    }

    for used in record.packages.iter().filter(|used| used.staged) {
        let home = used.home.as_ref();

        let needed = others
            .iter()
            .flat_map(|other| &other.packages)
            .any(|other| other.is(&used.attr, home));

        if !needed {
            packages_of(then, home).remove(&used.attr);
        }
    }

    then.home_packages.retain(|_, attrs| !attrs.is_empty());
}

/// Those of a user of Home Manager, or of the configuration itself.
pub fn packages_of<'a>(
    state: &'a mut ManagedState,
    home: Option<&UserName>,
) -> &'a mut BTreeSet<PackageAttr> {
    match home {
        Some(user) => state.home_packages.entry(user.clone()).or_default(),
        None => &mut state.packages,
    }
}
