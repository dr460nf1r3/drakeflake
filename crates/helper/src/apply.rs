use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::io::Read as _;

use drakeflake_plan::{MAX_PLAN_FILES, Parser, Refusal, WritePlan};

use crate::MAX_INPUT_BYTES;
use crate::error::HelperError;
use crate::exec::system_parser;
use crate::secure::{self, Trusted};

pub fn apply() -> Result<(), HelperError> {
    let mut bytes = Vec::new();
    std::io::stdin()
        .take(MAX_INPUT_BYTES.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(HelperError::ReadPlan)?;

    // Checked before decoding: the cut-off may split a character.
    check_size(bytes.len())?;

    let json = String::from_utf8(bytes).map_err(|err| {
        HelperError::ReadPlan(std::io::Error::new(std::io::ErrorKind::InvalidData, err))
    })?;

    apply_json(&json, Trusted::current(), &system_parser()?)
}

fn check_size(len: usize) -> Result<(), HelperError> {
    if u64::try_from(len).is_ok_and(|len| len <= MAX_INPUT_BYTES) {
        Ok(())
    } else {
        Err(HelperError::PlanTooLarge)
    }
}

pub const fn check_entries(writes: usize, removes: usize) -> Result<(), HelperError> {
    if writes <= MAX_PLAN_FILES && removes <= MAX_PLAN_FILES {
        Ok(())
    } else {
        Err(HelperError::PlanTooLarge)
    }
}

pub fn apply_json(json: &str, trusted: Trusted, parser: &Parser) -> Result<(), HelperError> {
    check_size(json.len())?;

    let plan: WritePlan = serde_json::from_str(json).map_err(HelperError::InvalidPlan)?;
    check_entries(plan.write.len(), plan.remove.len())?;

    // Resolving again at write time would follow a directory swapped for a symlink in between.
    let entry = if plan.write.contains_key(&plan.entry) {
        secure::canonical(&plan.entry).map_err(HelperError::ApplyPlan)?
    } else {
        plan.entry
    };

    let mut write = BTreeMap::new();

    for (path, text) in plan.write {
        let resolved = secure::canonical(&path).map_err(HelperError::ApplyPlan)?;

        // Two spellings of one file would silently keep only the last text.
        match write.entry(resolved) {
            Entry::Occupied(taken) => {
                return Err(HelperError::Refused(
                    Refusal::DuplicateTarget.in_file(taken.key()),
                ));
            }
            Entry::Vacant(free) => {
                free.insert(text);
            }
        }
    }

    let plan = WritePlan {
        entry,
        write,
        remove: plan
            .remove
            .iter()
            .map(|path| secure::canonical(path))
            .collect::<std::io::Result<_>>()
            .map_err(HelperError::ApplyPlan)?,
    };

    let validated = plan.validate(parser).map_err(HelperError::Refused)?;

    secure::apply_plan(&validated, trusted).map_err(applying)
}

/// A file refused on its write-time descriptor is a refusal, not a failed write.
fn applying(error: std::io::Error) -> HelperError {
    error
        .downcast::<Refusal>()
        .map_or_else(HelperError::ApplyPlan, HelperError::Refused)
}
