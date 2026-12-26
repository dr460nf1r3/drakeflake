use drakeflake_render::{OptionName, UserName, render_attr_name};

use super::fill::{BATTERY, HOME, Piece, USER, holes, names_a_user, pieces};
use super::groups_of;
use crate::GROUPS;
use crate::recipe::{Kind, Recipe};
use crate::world::{HOME_FOLDER, HOME_USER, World, home_option};

/// Every option that some answer of the recipe asks about.
#[must_use = "the names are only collected"]
pub fn reads(recipe: &Recipe, world: &World<'_>) -> Vec<OptionName> {
    let settings = recipe
        .settings
        .iter()
        .flat_map(|setting| setting.options.iter().map(|option| (option, setting.home)));

    let unless = recipe
        .refusals
        .iter()
        .flat_map(|refusal| &refusal.unless)
        .map(|option| (option, false));

    let on = recipe
        .questions
        .iter()
        .flat_map(|question| &question.choices)
        .filter_map(|choice| choice.on.as_ref())
        .chain(
            recipe
                .settings
                .iter()
                .filter_map(|setting| setting.on.as_ref()),
        )
        .map(|option| (option, false));

    let own = settings.chain(unless).chain(on).flat_map(|(option, home)| {
        for_users(option, world.users)
            .into_iter()
            .map(move |name| (name, home))
    });

    let rivals = GROUPS
        .iter()
        .filter(|group| {
            let mut options = recipe.settings.iter().flat_map(|setting| &setting.options);
            options.any(|option| group.options.iter().any(|member| member == option))
        })
        .flat_map(|group| &group.options)
        .chain(recipe.excludes.iter().map(|exclude| &exclude.option))
        .map(|option| (option.to_string(), false));

    let groups = world
        .users
        .iter()
        .filter(|_| !recipe.groups.is_empty())
        .map(|user| (groups_of(user), false));

    let mut names: Vec<OptionName> = own
        .chain(rivals)
        .chain(groups)
        .filter_map(|(name, home)| world.known(&name, home))
        .map(|known| known.read)
        .chain(people(recipe, world))
        .collect();

    names.sort_unstable();
    names.dedup();
    names
}

/// Where the home folders are, when the recipe writes one down.
fn people(recipe: &Recipe, world: &World<'_>) -> Vec<OptionName> {
    let defaults = recipe.questions.iter().map(|question| &question.default);
    let steps = recipe
        .steps
        .iter()
        .flat_map(|step| [&step.command, &step.line]);

    let texts = recipe
        .settings
        .iter()
        .flat_map(|setting| setting.input.iter().chain(&setting.nix));

    if !defaults
        .chain(steps)
        .chain(texts)
        .any(|text| names_a_user(text))
    {
        return Vec::new();
    }

    match world.kind {
        Kind::Home => vec![HOME_USER.into(), HOME_FOLDER.into()],
        Kind::Nixos | Kind::Darwin => world
            .home
            .map(|(user, _)| user)
            .into_iter()
            .chain(world.users)
            .map(home_option)
            .collect(),
    }
}

fn for_users(option: &str, users: &[UserName]) -> Vec<String> {
    if holes(option).any(|hole| hole == USER) {
        users
            .iter()
            .map(|user| filled(option, &render_attr_name(user.as_str())))
            .collect()
    } else {
        vec![probe(option)]
    }
}

/// An option name with something in each place, to look up whether there is such an option.
pub fn probe(option: &str) -> String {
    filled(option, USER)
}

fn filled(option: &str, user: &str) -> String {
    pieces(option)
        .into_iter()
        .map(|piece| match piece {
            Piece::Plain(plain) => plain,
            Piece::Hole(BATTERY) => "BAT0",
            Piece::Hole(USER | HOME) => user,
            Piece::Hole(_) => "name",
        })
        .collect()
}
