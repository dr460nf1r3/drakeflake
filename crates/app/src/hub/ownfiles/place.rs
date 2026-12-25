use std::path::{Path, PathBuf};

use drakeflake_checkup::FLAKE_FILE;
use drakeflake_edit::{EditError, current, name_in, remove, written};
use drakeflake_plan::has_generated_header;
use drakeflake_render::{NixValue, OptionName};
use drakeflake_validate::{OptionType, value_to_input};
use rustix::fs::{Access, access};
use serde_json::Value;

use super::error::OwnFileError;
use super::{OwnOption, shown_name};

/// A file that may be written, with every link resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inside {
    /// Relative to the flake folder.
    pub name: String,
    pub path: PathBuf,
}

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

/// The setting of one option in a file of the user.
pub struct Own {
    pub file: Inside,
    pub text: String,
    pub name: OptionName,
}

impl Inside {
    pub fn read(&self) -> Result<String, OwnFileError> {
        std::fs::read_to_string(&self.path).map_err(|source| OwnFileError::Missing {
            file: self.name.clone(),
            source,
        })
    }

    pub fn read_own(&self) -> Result<String, OwnFileError> {
        let text = self.read()?;

        if has_generated_header(&text) {
            Err(OwnFileError::Generated(self.name.clone()))
        } else {
            Ok(text)
        }
    }
}

impl Own {
    pub fn read(dir: &Path, option: &OptionName, file: &Path) -> Result<Self, OwnFileError> {
        let file = inside(dir, file)?;
        let text = file.read_own()?;
        let name = name_in(&text, option).ok_or(EditError::NotFound)?;
        Ok(Self { file, text, name })
    }

    fn input(&self, type_name: &str) -> Result<String, OwnFileError> {
        input_of(&self.text, &self.name, type_name)
    }

    pub fn without(&self) -> Result<String, OwnFileError> {
        if self.file.name == FLAKE_FILE {
            return Err(OwnFileError::FlakeFile);
        }

        Ok(remove(&self.text, &self.name)?)
    }
}

/// `file` can be relative to the flake folder `dir`.
pub(in crate::hub) fn inside(dir: &Path, file: &Path) -> Result<Inside, OwnFileError> {
    let shown = shown_name(dir, file);

    let resolve = |path: &Path| {
        path.canonicalize().map_err(|source| OwnFileError::Missing {
            file: shown.clone(),
            source,
        })
    };

    let root = resolve(dir)?;
    let path = resolve(&root.join(file))?;

    let Some(name) = path.strip_prefix(&root).ok().and_then(Path::to_str) else {
        return Err(OwnFileError::Outside(shown));
    };

    let name = name.to_owned();

    if !path.is_file() || path.extension().is_none_or(|extension| extension != "nix") {
        return Err(OwnFileError::NotAFile(shown));
    }

    // The new text replaces the file, so the folder has to be writable too.
    let writable = access(&path, Access::WRITE_OK).is_ok()
        && path
            .parent()
            .is_some_and(|folder| access(folder, Access::WRITE_OK).is_ok());

    if writable {
        Ok(Inside { name, path })
    } else {
        Err(OwnFileError::ReadOnly(shown))
    }
}

#[must_use = "only looks at the file"]
/// For the files of the system, where a setting of a Home Manager user has its whole name. Without it, the option is
/// one of the system.
pub fn sets_by_full_name(text: &str, option: &OptionName) -> bool {
    name_in(text, option).as_ref() == Some(option)
}

/// The value of `option` as its editor shows it.
pub fn input_in(text: &str, option: &OptionName, type_name: &str) -> Result<String, OwnFileError> {
    input_of(
        text,
        &name_in(text, option).ok_or(EditError::NotFound)?,
        type_name,
    )
}

fn input_of(text: &str, name: &OptionName, type_name: &str) -> Result<String, OwnFileError> {
    let value = current(text, name)?;

    // Without an input the editor starts empty.
    Ok(json(&value)
        .and_then(|value| value_to_input(&OptionType::from(type_name), &value))
        .unwrap_or_default())
}

pub fn place(dir: &Path, option: &OwnOption, file: PathBuf) -> Place {
    let own = match Own::read(dir, &option.name, &file) {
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

    let input = own.input(&option.type_name);

    let expression = match &input {
        Err(OwnFileError::Edit(
            EditError::Condition | EditError::Expression | EditError::Comments,
        )) => written(&own.text, &own.name).ok(),
        Ok(_) | Err(_) => None,
    };

    Place {
        file,
        input,
        expression,
        removal: own.without().map(drop).map_err(|error| error.to_string()),
    }
}

pub fn json(value: &NixValue) -> Option<Value> {
    match value {
        NixValue::Bool(flag) => Some(Value::from(*flag)),
        NixValue::Int(number) => Some(Value::from(*number)),
        NixValue::Float(number) => Some(Value::from(*number)),
        NixValue::Str(text) => Some(Value::from(text.as_str())),
        NixValue::Null => Some(Value::Null),
        NixValue::List(items) => items.iter().map(json).collect(),
        NixValue::Attrs(_) | NixValue::Raw(_) => None,
    }
}
