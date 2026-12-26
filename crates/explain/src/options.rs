use drakeflake_render::{OptionName, render_attr_name};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    Option {
        name: OptionName,
        files: Vec<String>,
        fix: Fix,
    },
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fix {
    Rename(OptionName),
    /// The new option takes another type, so the value has to be written again.
    Rewrite(OptionName),
    Remove,
    /// No module declares the option, and none says what became of it.
    Unknown,
}

/// A warning or a failed assertion that nixpkgs makes for a renamed, changed or removed option.
/// The text is the advice that comes with it.
#[must_use = "only reads the message"]
pub fn option_problem(message: &str) -> Option<(Problem, &str)> {
    let (user, message) = match message.split_once(" profile: ") {
        Some((user, rest)) if rest.starts_with("The option ") => (Some(user), rest),
        _ => (None, message),
    };

    let named = |name: &str| in_profile(user, name);

    if let Some(rest) = message.strip_prefix("The option definition `") {
        let (name, rest) = rest.split_once("' in ")?;
        let (files, rest) = rest.split_once(" no longer has any effect")?;
        let advice = rest.split_once('\n').map_or("", |(_, advice)| advice);

        return Some((problem(named(name), files, Fix::Remove), advice.trim()));
    }

    let (name, rest) = message
        .strip_prefix("The option `")?
        .split_once("' defined in ")?;

    let (files, fix) = if let Some((files, to)) = rest.split_once(" has been renamed to `") {
        (files, Fix::Rename(named(to.split_once('\'')?.0)))
    } else {
        let (files, to) = rest.split_once(" has been changed to `")?;
        (files, Fix::Rewrite(named(to.split_once('\'')?.0)))
    };

    Some((problem(named(name), files, fix), ""))
}

/// The first text in quotes that has the form of an option.
#[must_use = "only reads the message"]
pub fn quoted_option(message: &str) -> Option<OptionName> {
    message
        .split('`')
        .skip(1)
        .filter_map(|rest| rest.split('\'').next())
        .find(|name| {
            name.contains('.') && !name.contains(|char: char| char.is_whitespace() || char == '/')
        })
        .map(OptionName::from)
}

fn in_profile(user: Option<&str>, name: &str) -> OptionName {
    user.map_or_else(
        || name.into(),
        |user| format!("home-manager.users.{}.{name}", render_attr_name(user)).into(),
    )
}

fn problem(name: OptionName, files: &str, fix: Fix) -> Problem {
    Problem::Option {
        name,
        files: files.split(" and `").map(file_of).collect(),
        fix,
    }
}

/// A module of a flake adds how it was imported, as in `/nix/store/…/module.nix, via option …`.
fn file_of(quoted: &str) -> String {
    let file = quoted.trim_matches(['`', '\'']);

    file.split_once(", via ")
        .map_or(file, |(file, _)| file)
        .to_owned()
}

/// The files of the definitions that nixpkgs lists below an error of an option.
pub fn files_in<'a>(lines: impl Iterator<Item = &'a str>) -> Vec<String> {
    lines
        .filter_map(|line| line.trim().strip_prefix("- In `")?.split_once("':"))
        .map(|(file, _)| file_of(file))
        .collect()
}
