mod finding;
mod glossary;
mod pattern;
mod rule;
mod rules;
mod source;
mod structure;
#[cfg(test)]
mod tests;
mod words;

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context as _, Result};
use finding::Located;
use source::Lang;

const DEFAULT_ROOTS: [&str; 2] = ["crates", "src/qml"];
const SKIPPED_DIRS: [&str; 5] = ["target", ".git", ".direnv", "node_modules", "result"];

fn main() -> ExitCode {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let roots = if args.is_empty() {
        DEFAULT_ROOTS.iter().map(PathBuf::from).collect()
    } else {
        args
    };

    match run(&roots) {
        Ok(0) => ExitCode::SUCCESS,
        Ok(_) => ExitCode::FAILURE,
        Err(error) => {
            // A closed stderr leaves nowhere to report the error.
            writeln!(std::io::stderr(), "drakeflake-lint: {error:#}").ok();
            ExitCode::from(2)
        }
    }
}

fn run(roots: &[PathBuf]) -> Result<usize> {
    source::check_grammars()?;
    structure::check_rules()?;
    let here = std::env::current_dir().context("cannot find the current folder")?;

    let mut files = Vec::new();
    for root in roots {
        files.extend(collect_files(root)?);
    }

    files.sort_by(|(left, _), (right, _)| left.cmp(right));

    let mut out = std::io::stdout().lock();
    let mut count = 0;

    for (path, lang) in &files {
        let text =
            fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;

        let findings = rules::lint_file(in_repository(path, &here), *lang, &text)
            .with_context(|| format!("cannot lint {}", path.display()))?;

        for finding in findings {
            writeln!(
                out,
                "{}\n",
                Located {
                    path,
                    finding: &finding
                }
            )
            .context("cannot write the report")?;
            count += 1;
        }
    }

    writeln!(
        std::io::stderr(),
        "drakeflake-lint: {count} findings in {} files",
        files.len()
    )
    .ok();
    Ok(count)
}

/// The rules name files from the root of the repository, where the linter runs.
fn in_repository<'a>(path: &'a Path, here: &Path) -> &'a Path {
    path.strip_prefix(here)
        .or_else(|_| path.strip_prefix("."))
        .unwrap_or(path)
}

fn collect_files(path: &Path) -> Result<Vec<(PathBuf, Lang)>> {
    if path.is_file() {
        return Ok(Lang::of(path)
            .map(|lang| (path.to_owned(), lang))
            .into_iter()
            .collect());
    }

    let mut files = Vec::new();

    let entries = fs::read_dir(path).with_context(|| format!("cannot read {}", path.display()))?;

    for entry in entries {
        let entry = entry.with_context(|| format!("cannot read {}", path.display()))?;
        let child = entry.path();
        let skipped = child
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| SKIPPED_DIRS.contains(&name));

        if !skipped {
            files.extend(collect_files(&child)?);
        }
    }

    Ok(files)
}
