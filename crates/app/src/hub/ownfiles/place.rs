use std::path::PathBuf;

use drakeflake_checkup::FLAKE_FILE;
use drakeflake_edit::{EditError, Module};
use drakeflake_render::OptionName;
use drakeflake_validate::{OptionType, value_to_input};

use super::super::changeset::json;
use super::OwnOption;
use super::error::OwnFileError;
use super::files::{Files, OwnFile};

/// What can be done with the setting of one option in one file.
#[derive(Debug)]
pub struct Place {
    pub file: PathBuf,
    /// The value as the editor of the option shows it.
    pub input: Result<String, OwnFileError>,
    /// The whole value, when only its text can be edited.
    pub expression: Option<String>,
    pub removal: Result<(), String>,
}

pub fn without(file: &OwnFile, option: &OptionName) -> Result<String, OwnFileError> {
    if file.name == FLAKE_FILE {
        return Err(OwnFileError::FlakeFile);
    }

    Ok(file.module().remove(option)?)
}

/// The value of `option` as its editor shows it.
pub fn input_in(
    module: Module<'_>,
    option: &OptionName,
    type_name: &str,
) -> Result<String, OwnFileError> {
    let value = module.current(option)?;

    // Without an input the editor starts empty.
    Ok(json(&value)
        .and_then(|value| value_to_input(&OptionType::from(type_name), &value))
        .unwrap_or_default())
}

pub fn place(files: &Files, option: &OwnOption, file: PathBuf) -> Place {
    let own = match files.open_with(&file, &option.name) {
        Ok(own) => own,
        Err(error) => {
            return Place {
                file,
                expression: None,
                removal: Err(error.to_string()),
                input: Err(error),
            };
        }
    };

    let input = input_in(own.module(), &option.name, &option.type_name);

    let expression = match &input {
        Err(OwnFileError::Edit(
            EditError::Condition | EditError::Expression | EditError::Comments,
        )) => own.module().written(&option.name).ok(),
        Ok(_) | Err(_) => None,
    };

    Place {
        file,
        input,
        expression,
        removal: without(&own, &option.name)
            .map(drop)
            .map_err(|error| error.to_string()),
    }
}
