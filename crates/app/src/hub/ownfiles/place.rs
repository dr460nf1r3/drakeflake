use std::path::{Path, PathBuf};

use drakeflake_edit::{current, name_in};
use drakeflake_plan::has_generated_header;
use drakeflake_render::NixValue;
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

/// Whether the setting of one option in one file can be changed there.
#[derive(Debug)]
pub struct Place {
    pub file: PathBuf,
    /// The value as the editor of the option shows it.
    pub input: Result<String, OwnFileError>,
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
pub fn place(dir: &Path, option: &OwnOption, file: PathBuf) -> Place {
    Place {
        input: input_of(dir, option, &file),
        file,
    }
}

fn input_of(dir: &Path, option: &OwnOption, file: &Path) -> Result<String, OwnFileError> {
    let text = inside(dir, file)?.read_own()?;
    let name = name_in(&text, &option.name).ok_or(drakeflake_edit::EditError::NotFound)?;
    let value = current(&text, &name)?;
    let ty = OptionType::from(option.type_name.as_str());

    // Without an input the editor starts empty.
    Ok(json(&value)
        .and_then(|value| value_to_input(&ty, &value))
        .unwrap_or_default())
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
