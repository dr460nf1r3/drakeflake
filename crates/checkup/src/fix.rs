use core::cmp::Reverse;
use core::time::Duration;
use std::ffi::OsStr;

use drakeflake_edit::Module;
use drakeflake_exec::{Context, Invocation};

use crate::edit::{follow, remove_input};
use crate::error::CheckupError;
use crate::finding::{Fix, Replacement};
use crate::tools::Tool;

const TIMEOUT: Duration = Duration::from_mins(1);

/// The text of `file` with the `fixes`. Two that overlap are not both applied, so the next check
/// finds the other one again.
///
/// Nix refuses to follow an input that another fix removes, so that follow is left out as well.
pub fn fixed(
    exec: &Context,
    file: &str,
    text: &str,
    fixes: &[Fix],
) -> Result<String, CheckupError> {
    let mut done = replaced(text, fixes);

    for fix in fixes {
        let next = match fix {
            Fix::RemoveInput(input) => remove_input(&done, input),
            Fix::Follow {
                parent,
                child,
                target,
            } if !fixes.contains(&Fix::RemoveInput(target.clone())) => {
                follow(&done, parent, child, target)
            }
            Fix::RemoveSetting {
                option,
                imported_by,
            } => Module::new(&done, *imported_by).remove(option).ok(),
            Fix::Follow {
                parent: _,
                child: _,
                target: _,
            }
            | Fix::DeadCode
            | Fix::Replace(_) => None,
        };

        if let Some(next) = next {
            done = next;
        }
    }

    if fixes.contains(&Fix::DeadCode) {
        done = without_dead_code(exec, &done)?;
    }

    if done == text {
        return Err(CheckupError::NothingToFix(file.to_owned()));
    }

    if rnix::Root::parse(&done).errors().is_empty() {
        Ok(done)
    } else {
        Err(CheckupError::Broken(file.to_owned()))
    }
}

fn replaced(text: &str, fixes: &[Fix]) -> String {
    let mut wanted: Vec<&Replacement> = fixes
        .iter()
        .filter_map(|fix| match fix {
            Fix::Replace(replacement) => Some(replacement),
            Fix::RemoveInput(_)
            | Fix::DeadCode
            | Fix::RemoveSetting {
                option: _,
                imported_by: _,
            }
            | Fix::Follow {
                parent: _,
                child: _,
                target: _,
            } => None,
        })
        .filter(|wanted| text.get(wanted.range.clone()) == Some(wanted.old.as_str()))
        .collect();

    // From the end, so the earlier ranges stay right.
    wanted.sort_by_key(|replacement| Reverse((replacement.range.start, replacement.range.end)));

    let mut done = text.to_owned();
    let mut free = text.len();

    for replacement in wanted {
        if replacement.range.end <= free {
            done.replace_range(replacement.range.clone(), &replacement.new);
            free = replacement.range.start;
        }
    }

    done
}

fn without_dead_code(exec: &Context, text: &str) -> Result<String, CheckupError> {
    let folder = tempfile::tempdir().map_err(CheckupError::Temporary)?;
    let copy = folder.path().join("file.nix");
    std::fs::write(&copy, text).map_err(CheckupError::Temporary)?;

    let args = [
        OsStr::new("--edit"),
        OsStr::new("--quiet"),
        OsStr::new("--"),
        copy.as_os_str(),
    ];

    let answer = exec
        .run(Invocation::new(Tool::Deadnix.name(), args, TIMEOUT))
        .map_err(CheckupError::Run)?;

    if answer.success() {
        std::fs::read_to_string(&copy).map_err(CheckupError::Temporary)
    } else {
        Err(CheckupError::Tool {
            tool: Tool::Deadnix,
            message: answer.stderr().trim().to_owned(),
        })
    }
}

/// The hunks of a unified diff, without the names of the files.
pub fn diff(exec: &Context, before: &str, after: &str) -> Result<String, CheckupError> {
    let folder = tempfile::tempdir().map_err(CheckupError::Temporary)?;
    let write = |name: &str, text: &str| {
        std::fs::write(folder.path().join(name), text).map_err(CheckupError::Temporary)
    };

    write("before", before)?;
    write("after", after)?;

    let args = [
        "diff",
        "--no-index",
        "--no-color",
        "--no-ext-diff",
        "before",
        "after",
    ];

    let answer = exec
        .run(
            Invocation::new("git", args, TIMEOUT)
                .cwd(Some(folder.path()))
                .failure(log::Level::Debug),
        )
        .map_err(CheckupError::Run)?;

    let text = answer.stdout();
    let hunks = text.find("@@").and_then(|start| text.get(start..));
    Ok(hunks.unwrap_or_default().to_owned())
}

#[cfg(test)]
mod tests;
