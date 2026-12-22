use std::fs::{self, File};
use std::io::{BufRead as _, BufReader, ErrorKind, Read as _};
use std::path::{Path, PathBuf};

use drakeflake_plan::{HEADER, MAX_PLAN_FILES, Refusal, STATE_PREFIX};

/// Layout rules may nest files, but never this deep.
const MAX_DEPTH: usize = 8;
/// Matches the header scan in `drakeflake_plan`, where the state line is looked for.
const HEADER_SCAN_LINES: usize = 10;

enum Generated {
    Part,
    Entry,
    Foreign,
}

/// Hand-written files, notes, hidden folders and symlinks in the parts folder are never listed.
/// A folder holding another entry belongs to that entry and is skipped whole.
pub fn generated_parts(folder: &Path) -> Result<Vec<PathBuf>, Refusal> {
    let mut found = Vec::new();
    walk(folder, 0, &mut found)?;
    found.sort();
    Ok(found)
}

fn walk(folder: &Path, depth: usize, found: &mut Vec<PathBuf>) -> Result<(), Refusal> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(err) if err.kind() == ErrorKind::NotFound && depth == 0 => return Ok(()),
        Err(err) => return Err(io("list", folder, err)),
    };

    let mut parts = Vec::new();
    let mut folders = Vec::new();

    for entry in entries {
        let entry = entry.map_err(|err| io("list", folder, err))?;
        let path = entry.path();

        if entry.file_name().as_encoded_bytes().starts_with(b".") {
            continue;
        }

        let kind = entry.file_type().map_err(|err| io("inspect", &path, err))?;

        if kind.is_dir() {
            if depth < MAX_DEPTH {
                folders.push(path);
            }

            continue;
        }

        // A symlink or special file is never ours, and opening a FIFO would block.
        #[expect(
            clippy::filetype_is_file,
            reason = "only regular files are read and listed"
        )]
        let regular = kind.is_file();

        if !regular || path.extension().is_none_or(|ext| ext != "nix") {
            continue;
        }

        match generated_kind(&path)? {
            Generated::Entry if depth > 0 => return Ok(()),
            Generated::Part => {
                if found.len() + parts.len() >= MAX_PLAN_FILES {
                    return Err(Refusal::TooManyFiles(found.len() + parts.len() + 1));
                }

                parts.push(path);
            }
            Generated::Entry | Generated::Foreign => {}
        }
    }

    found.append(&mut parts);

    for sub in folders {
        walk(&sub, depth + 1, found)?;
    }

    Ok(())
}

fn byte_limit(text: &str) -> u64 {
    u64::try_from(text.len()).unwrap_or(u64::MAX)
}

fn generated_kind(path: &Path) -> Result<Generated, Refusal> {
    let mut reader = BufReader::new(File::open(path).map_err(|err| io("read", path, err))?);
    let mut start = Vec::with_capacity(HEADER.len());
    (&mut reader)
        .take(byte_limit(HEADER))
        .read_to_end(&mut start)
        .map_err(|err| io("read", path, err))?;

    if start != HEADER.as_bytes() {
        return Ok(Generated::Foreign);
    }

    let header_lines = HEADER.lines().count();

    for _ in header_lines..HEADER_SCAN_LINES {
        let mut line = Vec::with_capacity(STATE_PREFIX.len());
        let read = (&mut reader)
            .take(byte_limit(STATE_PREFIX))
            .read_until(b'\n', &mut line)
            .map_err(|err| io("read", path, err))?;

        if read == 0 {
            break;
        }

        if line == STATE_PREFIX.as_bytes() {
            return Ok(Generated::Entry);
        }

        if !line.ends_with(b"\n") {
            reader
                .skip_until(b'\n')
                .map_err(|err| io("read", path, err))?;
        }
    }

    Ok(Generated::Part)
}

fn io(action: &'static str, path: &Path, source: std::io::Error) -> Refusal {
    Refusal::Io {
        action,
        path: path.to_path_buf(),
        source,
    }
}
