use std::path::{Path, PathBuf};

use drakeflake_checkup::FLAKE_FILE;
use drakeflake_edit::{EditError, ImportedBy, Module};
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
pub struct Own<'a> {
    pub file: Inside,
    pub text: String,
    pub option: &'a OptionName,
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

impl<'a> Own<'a> {
    pub fn read(dir: &Path, option: &'a OptionName, file: &Path) -> Result<Self, OwnFileError> {
        let file = inside(dir, file)?;
        let text = file.read_own()?;
        let own = Self { file, text, option };

        if own.module().sets(option) {
            Ok(own)
        } else {
            Err(EditError::NotFound.into())
        }
    }

    pub fn module(&self) -> Module<'_> {
        Module::new(&self.text, ImportedBy::Unknown)
    }

    pub fn without(&self) -> Result<String, OwnFileError> {
        if self.file.name == FLAKE_FILE {
            return Err(OwnFileError::FlakeFile);
        }

        Ok(self.module().remove(self.option)?)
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
