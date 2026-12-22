mod finding;
mod pattern;
mod rule;
mod rules;
mod source;
#[cfg(test)]
mod tests;
mod words;

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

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
            writeln!(std::io::stderr(), "drakeflake-lint: {error}").ok();
            ExitCode::from(2)
        }
    }
}

fn run(roots: &[PathBuf]) -> Result<usize, String> {
    source::check_grammars().map_err(|err| err.to_string())?;

    let mut files = Vec::new();
    for root in roots {
        files.extend(collect_files(root)?);
    }

    files.sort();

    let mut out = std::io::stdout().lock();
    let mut count = 0;

    for path in &files {
        let Some(lang) = Lang::of(path) else {
            continue;
        };

        let text = fs::read_to_string(path)
            .map_err(|err| format!("cannot read {}: {err}", path.display()))?;

        let findings = rules::lint_text(lang, &text)
            .map_err(|err| format!("cannot lint {}: {err}", path.display()))?;

        for finding in findings {
            writeln!(
                out,
                "{}\n",
                Located {
                    path,
                    finding: &finding
                }
            )
            .map_err(|err| format!("cannot write the report: {err}"))?;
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

fn collect_files(path: &Path) -> Result<Vec<PathBuf>, String> {
    if path.is_file() {
        return Ok(Lang::of(path)
            .map(|_| path.to_owned())
            .into_iter()
            .collect());
    }

    let mut files = Vec::new();

    let entries =
        fs::read_dir(path).map_err(|err| format!("cannot read {}: {err}", path.display()))?;

    for entry in entries {
        let entry = entry.map_err(|err| format!("cannot read {}: {err}", path.display()))?;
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
