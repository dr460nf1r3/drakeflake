mod validated;

#[cfg(test)]
mod tests;

use std::borrow::Cow;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use log::warn;
use serde::{Deserialize, Serialize};

pub use self::validated::ValidatedPlan;
use crate::refusal::Refusal;
use crate::resolve::resolve_parent;
use crate::syntax::Parser;
use crate::target::{
    check_generated_content, check_local_remove_target, check_local_write_target, check_path_shape,
    check_remove_target, check_write_content, check_write_target,
};

/// Each file costs the helper a root `sync`, so a plan of tiny files must stay bounded.
pub const MAX_PLAN_FILES: usize = 1024;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WritePlan {
    /// Swapped in last, since it imports the others. Empty only in a plan that writes nothing.
    pub entry: PathBuf,
    pub write: BTreeMap<PathBuf, String>,
    pub remove: Vec<PathBuf>,
}

impl WritePlan {
    pub fn validate(self, parser: &Parser) -> Result<ValidatedPlan, Refusal> {
        self.check_each(
            check_write_target,
            |text| check_write_content(text, parser),
            check_remove_target,
        )?;

        Ok(ValidatedPlan::new(self))
    }

    /// Without the flake rule, since the output file may be configured elsewhere, and without the parse check, which the app already ran.
    pub fn validate_local(self) -> Result<ValidatedPlan, Refusal> {
        let plan = self.resolved()?;

        plan.check_each(
            check_local_write_target,
            check_generated_content,
            check_local_remove_target,
        )?;

        Ok(ValidatedPlan::new(plan))
    }

    /// Resolved as the helper resolves, so two spellings of one file are refused by both writers.
    pub fn resolved(self) -> Result<Self, Refusal> {
        let resolve = |path: &Path| {
            check_path_shape(path)
                .and_then(|()| {
                    resolve_parent(path).map_err(|err| Refusal::io("resolve", path, err))
                })
                .map_err(|err| err.in_file(path))
        };

        let entry = if self.write.contains_key(&self.entry) {
            resolve(&self.entry)?
        } else {
            self.entry
        };

        let mut write = BTreeMap::new();

        for (path, text) in self.write {
            let resolved = resolve(&path)?;

            if write.insert(resolved.clone(), text).is_some() {
                return Err(Refusal::DuplicateTarget.in_file(&resolved));
            }
        }

        let remove = self
            .remove
            .iter()
            .map(|path| resolve(path))
            .collect::<Result<_, _>>()?;

        Ok(Self {
            entry,
            write,
            remove,
        })
    }

    fn check_each(
        &self,
        target: impl Fn(&Path) -> Result<(), Refusal>,
        content: impl Fn(&str) -> Result<(), Refusal>,
        removal: impl Fn(&Path) -> Result<(), Refusal>,
    ) -> Result<(), Refusal> {
        let refused = |path: &Path, cause: Refusal| {
            warn!("refused {}: {cause}", path.display());
            cause.in_file(path)
        };

        if self.write.len() > MAX_PLAN_FILES || self.remove.len() > MAX_PLAN_FILES {
            let count = self.write.len().max(self.remove.len());
            return Err(Refusal::TooManyFiles(count));
        }

        if !self.write.is_empty() && !self.write.contains_key(&self.entry) {
            return Err(refused(&self.entry, Refusal::EntryNotWritten));
        }

        if let Some(path) = self
            .remove
            .iter()
            .find(|path| self.write.contains_key(*path))
        {
            return Err(refused(path, Refusal::BothWrittenAndRemoved));
        }

        // On a case-insensitive file system two spellings are one file, so only the last text would survive.
        if let Some(path) = duplicate_target(self.write.keys()) {
            return Err(refused(path, Refusal::DuplicateTarget));
        }

        for (path, text) in &self.write {
            target(path).map_err(|err| refused(path, err))?;
            content(text).map_err(|err| refused(path, err))?;
        }

        for path in &self.remove {
            removal(path).map_err(|err| refused(path, err))?;
        }

        Ok(())
    }
}

fn duplicate_target<'a>(mut paths: impl Iterator<Item = &'a PathBuf>) -> Option<&'a PathBuf> {
    let mut seen = HashSet::new();

    paths.find(|path| !seen.insert(fold_case(path)))
}

/// Compared lower cased, as HFS+ and APFS compare names.
#[cfg(target_os = "macos")]
fn fold_case(path: &Path) -> Cow<'_, Path> {
    Cow::Owned(PathBuf::from(path.to_string_lossy().to_lowercase()))
}

#[cfg(not(target_os = "macos"))]
const fn fold_case(path: &Path) -> Cow<'_, Path> {
    Cow::Borrowed(path)
}
