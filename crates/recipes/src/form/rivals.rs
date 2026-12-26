use std::collections::BTreeMap;

use drakeflake_render::OptionName;

use super::{Form, Rival};
use crate::GROUPS;
use crate::world::World;

pub fn find(form: &Form<'_>, world: &World<'_>, answers: &BTreeMap<&str, String>) -> Vec<Rival> {
    let turned_on = |option: &OptionName| {
        form.settings
            .iter()
            .any(|wanted| wanted.known.option == *option && wanted.input == "true")
    };

    let shared = GROUPS
        .iter()
        .filter(|group| group.options.iter().any(turned_on))
        .flat_map(|group| {
            let title = group.title.as_str();
            group.options.iter().map(move |option| (option, title))
        });

    let own = form
        .recipe
        .excludes
        .iter()
        .filter(|exclude| exclude.when.fits(answers))
        .map(|exclude| (&exclude.option, ""));

    shared
        .chain(own)
        .filter(|(option, _)| !turned_on(option))
        .filter_map(|(option, title)| {
            let known = world.known(option.as_str(), false)?;
            Some(Rival { known, title })
        })
        .collect()
}
