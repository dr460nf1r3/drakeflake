use drakeflake_validate::{Editor, OptionType};

/// What stands between the items of a list as it is typed, or `None` for what is not such a list.
pub fn separator(type_name: &str) -> Option<char> {
    let Editor::List(element) = OptionType::from(type_name).editor else {
        return None;
    };

    match *element {
        Editor::Package | Editor::Bool | Editor::Int { min: _, max: _ } | Editor::Float => {
            Some(' ')
        }
        Editor::Str | Editor::Path | Editor::Enum(_) => Some('\n'),
        Editor::Lines | Editor::List(_) | Editor::Raw => None,
    }
}

pub fn items(input: &str, separator: char) -> Vec<&str> {
    let parts: Vec<&str> = if separator == '\n' {
        input.lines().map(str::trim).collect()
    } else {
        input
            .split(|ch: char| ch == ',' || ch.is_whitespace())
            .map(bare)
            .collect()
    };

    parts.into_iter().filter(|part| !part.is_empty()).collect()
}

/// `input` with those of `more` that it lacks.
pub fn join(input: &str, more: &str, separator: char) -> String {
    let mut all = items(input, separator);

    for item in items(more, separator) {
        if !all.contains(&item) {
            all.push(item);
        }
    }

    all.join(&separator.to_string())
}

fn bare(attr: &str) -> &str {
    attr.strip_prefix("pkgs.").unwrap_or(attr)
}
