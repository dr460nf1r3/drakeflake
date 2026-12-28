//! deadnix and statix.

use core::time::Duration;
use std::ffi::OsStr;
use std::path::Path;

use drakeflake_exec::{Context, Invocation};
use drakeflake_validate::Site;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::error::CheckupError;
use crate::finding::{Finding, Fix, Kind, Replacement};
use crate::inputs::SourceFile;

const TIMEOUT: Duration = Duration::from_mins(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Deadnix,
    Statix,
}

impl Tool {
    pub const ALL: [Self; 2] = [Self::Deadnix, Self::Statix];

    /// Both the program and its package.
    #[must_use = "only returns the name"]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Deadnix => "deadnix",
            Self::Statix => "statix",
        }
    }
}

#[derive(Deserialize)]
struct DeadFile {
    file: String,
    results: Vec<Dead>,
}

/// A syntax error has no place.
#[derive(Deserialize)]
struct Dead {
    message: String,
    line: Option<usize>,
    column: Option<usize>,
}

#[derive(Deserialize)]
struct LintedFile {
    file: String,
    report: Vec<Lint>,
}

#[derive(Deserialize)]
struct Lint {
    code: u32,
    #[serde(default)]
    note: String,
    diagnostics: Vec<Diagnostic>,
}

#[derive(Deserialize)]
struct Diagnostic {
    at: Span,
    message: String,
    suggestion: Option<Suggestion>,
}

#[derive(Deserialize)]
struct Suggestion {
    at: Span,
    fix: String,
}

#[derive(Deserialize)]
struct Span {
    from: Spot,
    to: Spot,
}

/// Both tools count bytes from 1.
#[derive(Deserialize, Clone, Copy)]
struct Spot {
    line: usize,
    column: usize,
}

impl From<Spot> for Site {
    fn from(spot: Spot) -> Self {
        Self {
            line: spot.line,
            column: spot.column,
        }
    }
}

/// What `tool` finds in `files`, which are in the folder `dir`.
pub fn run_tool(
    exec: &Context,
    tool: Tool,
    dir: &Path,
    files: &[SourceFile],
) -> Result<Vec<Finding>, CheckupError> {
    let args: Vec<&OsStr> = match tool {
        Tool::Deadnix => ["--output-format", "json", "--"]
            .into_iter()
            .chain(files.iter().map(|file| file.name.as_str()))
            .map(OsStr::new)
            .collect(),
        // It takes a single path, and the settings in statix.toml from there.
        Tool::Statix => ["check", "--format", "json", "."].map(OsStr::new).to_vec(),
    };

    let answer = exec
        .run(
            Invocation::new(tool.name(), args, TIMEOUT)
                .cwd(Some(dir))
                .failure(log::Level::Debug),
        )
        .map_err(CheckupError::Run)?;

    // Both print their findings with the code 0 or 1, depending on the version.
    if !matches!(answer.code(), Some(0_i32 | 1_i32)) {
        let last = answer.stderr().trim().lines().next_back();

        return Err(CheckupError::Tool {
            tool,
            message: last.unwrap_or("it printed no reason").to_owned(),
        });
    }

    // statix ends with the code 0 when it cannot read its settings.
    if answer.stdout().trim().is_empty()
        && let Some(first) = answer.stderr().trim().lines().next()
    {
        return Err(CheckupError::Tool {
            tool,
            message: first.to_owned(),
        });
    }

    match tool {
        Tool::Deadnix => dead_code(answer.stdout()),
        Tool::Statix => lints(answer.stdout(), files),
    }
    .map_err(|source| CheckupError::BadAnswer { tool, source })
}

fn dead_code(answer: &str) -> Result<Vec<Finding>, serde_json::Error> {
    let mut found = Vec::new();

    for DeadFile { file, results } in each::<DeadFile>(answer)? {
        for dead in results {
            let (Some(line), Some(column)) = (dead.line, dead.column) else {
                continue;
            };

            found.push(Finding {
                kind: Kind::DeadCode,
                file: relative(&file).to_owned(),
                site: Site { line, column },
                text: dead.message,
                fix: Some(Fix::DeadCode),
            });
        }
    }

    Ok(found)
}

fn lints(answer: &str, files: &[SourceFile]) -> Result<Vec<Finding>, serde_json::Error> {
    let mut found = Vec::new();

    for LintedFile { file, report } in each::<LintedFile>(answer)? {
        let name = relative(&file);

        // statix also reads what the flake does not list.
        let Some(source) = files.iter().find(|source| source.name == name) else {
            continue;
        };

        // The code 0 is a syntax error, which every evaluation reports better.
        for lint in report.into_iter().filter(|lint| lint.code != 0) {
            // A key that is set several times is one lint with a diagnostic for each place.
            let is_one_place = lint.diagnostics.len() == 1;

            let Some(diagnostic) = lint.diagnostics.into_iter().next() else {
                continue;
            };

            let fix = diagnostic
                .suggestion
                .and_then(|suggestion| replacement(&source.text, suggestion));

            found.push(Finding {
                kind: Kind::Lint,
                file: name.to_owned(),
                site: diagnostic.at.from.into(),
                text: if is_one_place {
                    diagnostic.message
                } else {
                    lint.note
                },
                fix: fix.map(Fix::Replace),
            });
        }
    }

    Ok(found)
}

fn replacement(text: &str, suggestion: Suggestion) -> Option<Replacement> {
    let range = offset(text, suggestion.at.from)?..offset(text, suggestion.at.to)?;

    Some(Replacement {
        old: text.get(range.clone())?.to_owned(),
        range,
        new: suggestion.fix,
    })
}

fn offset(text: &str, spot: Spot) -> Option<usize> {
    let line_start = match spot.line.checked_sub(2) {
        None => 0,
        Some(breaks) => text.match_indices('\n').nth(breaks)?.0 + 1,
    };

    Some(line_start + spot.column.checked_sub(1)?)
}

/// One object after another.
fn each<T>(answer: &str) -> Result<Vec<T>, serde_json::Error>
where
    T: DeserializeOwned,
{
    serde_json::Deserializer::from_str(answer)
        .into_iter()
        .collect()
}

fn relative(file: &str) -> &str {
    file.strip_prefix("./").unwrap_or(file)
}

#[cfg(test)]
mod tests;
