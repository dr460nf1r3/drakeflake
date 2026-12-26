use core::fmt::Write as _;
use std::path::Path;

use drakeflake_file::Rendered;
use drakeflake_plan::STATE_PREFIX;
use drakeflake_state::ManagedState;
use serde_json::{Value, json};

use crate::hub::Hub;

pub fn render(hub: &Hub, plan: &ManagedState) -> String {
    match hub.render_plan(plan) {
        Ok((path, rendered)) => {
            let mut out = format!("### {}\n{}", path.display(), rendered.entry);
            for part in &rendered.parts {
                write!(out, "\n### {}\n{}", part.path.display(), part.text).ok();
            }

            out
        }
        Err(errors) => {
            log::debug!("preview cannot render: {errors:?}");
            format!("# Cannot render:\n# {}", errors.messages().join("\n# "))
        }
    }
}

/// Each file with its path, and the reason when nothing can be written.
pub fn files(hub: &Hub, plan: &ManagedState) -> Value {
    match hub.render_plan(plan) {
        Ok((path, rendered)) => files_value(&path, &rendered),
        Err(errors) => json!({ "files": [], "error": errors.messages().join("\n") }),
    }
}

pub(super) fn files_value(path: &Path, rendered: &Rendered) -> Value {
    let parts = rendered
        .parts
        .iter()
        .map(|part| (part.path.as_path(), part.text.as_str()));

    let files: Vec<Value> = core::iter::once((path, rendered.entry.as_str()))
        .chain(parts)
        .map(|(file, text)| json!({ "file": file.display().to_string(), "text": readable(text) }))
        .collect();

    json!({ "files": files, "error": "" })
}

/// The state is one long line that only the app reads.
fn readable(text: &str) -> String {
    text.lines()
        .map(|line| {
            if line.starts_with(STATE_PREFIX) {
                format!("{STATE_PREFIX}…\n")
            } else {
                format!("{line}\n")
            }
        })
        .collect::<String>()
        .trim_end()
        .to_owned()
}

#[cfg(test)]
mod tests;
