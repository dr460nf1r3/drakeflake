mod stale;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use drakeflake_plan::{Refusal, WritePlan, has_generated_header};
use log::debug;
pub use stale::generated_parts;

use crate::file_list::generated_files;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedFile {
    pub path: PathBuf,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rendered {
    pub entry: String,
    pub parts: Vec<RenderedFile>,
}

/// `parts` is relative to the entry's folder, and `None` when the parts sit beside the entry.
pub fn write_plan(
    entry: &Path,
    rendered: Rendered,
    previous_entry: Option<&str>,
    parts: Option<&Path>,
) -> Result<WritePlan, Refusal> {
    let dir = entry.parent().map_or_else(PathBuf::new, Path::to_path_buf);
    let mut write: BTreeMap<PathBuf, String> = rendered
        .parts
        .into_iter()
        .map(|part| (dir.join(part.path), part.text))
        .collect();

    write.insert(entry.to_path_buf(), rendered.entry);

    // A file list in a hand-written file is not ours to act on.
    let listed = previous_entry
        .filter(|text| has_generated_header(text))
        .and_then(generated_files);

    // Without a file list, stale parts are found on disk so they do not stay imported.
    // Beside a folder entry they share the folder with other hosts' files, so nothing is guessed.
    let candidates = match (listed, parts) {
        (Some(list), _) => list.into_iter().map(|path| dir.join(path)).collect(),
        (None, Some(parts)) => generated_parts(&dir.join(parts))?,
        (None, None) => Vec::new(),
    };

    let remove = candidates
        .into_iter()
        .filter(|path| !write.contains_key(path))
        .collect();

    let plan = WritePlan {
        entry: entry.to_path_buf(),
        write,
        remove,
    };

    debug!("planned {}", describe(&plan));
    Ok(plan)
}

fn describe(plan: &WritePlan) -> String {
    let list = |paths: &mut dyn Iterator<Item = &PathBuf>| {
        paths
            .map(|path| path.display().to_string())
            .collect::<Vec<_>>()
            .join(", ")
    };

    format!(
        "write [{}], remove [{}]",
        list(&mut plan.write.keys()),
        list(&mut plan.remove.iter())
    )
}
