use drakeflake_state::{InputMode, ManagedOption};
use drakeflake_validate::{Editor, OptionType};

/// What stands between the items of a list as it is typed, or `None` for what is not such a list.
pub fn separator(type_name: &str) -> Option<char> {
    match OptionType::from(type_name).editor {
        Editor::List(element) => match *element {
            Editor::Package => Some(' '),
            Editor::Str => Some('\n'),
            Editor::Bool
            | Editor::Int { min: _, max: _ }
            | Editor::Float
            | Editor::Lines
            | Editor::Path
            | Editor::Enum(_)
            | Editor::List(_)
            | Editor::Raw => None,
        },
        Editor::Bool
        | Editor::Int { min: _, max: _ }
        | Editor::Float
        | Editor::Str
        | Editor::Lines
        | Editor::Path
        | Editor::Enum(_)
        | Editor::Package
        | Editor::Raw => None,
    }
}

pub fn items(input: &str, separator: char) -> Vec<&str> {
    let parts: Vec<&str> = if separator == '\n' {
        input.lines().map(str::trim).collect()
    } else {
        input.split_whitespace().map(bare).collect()
    };

    parts.into_iter().filter(|part| !part.is_empty()).collect()
}

fn bare(attr: &str) -> &str {
    attr.strip_prefix("pkgs.").unwrap_or(attr)
}

pub fn is_expression(option: &ManagedOption) -> bool {
    option.mode == InputMode::Expression
}
