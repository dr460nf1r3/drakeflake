use std::fs;
use std::path::{Path, PathBuf};

/// The text of a file with one value. `None` when it cannot be read.
pub fn value(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    Some(text.trim().replace(char::is_control, ""))
}

/// A hexadecimal number, with the `0x` of PCI files or without it as in USB files.
pub fn hex<T>(path: &Path) -> Option<T>
where
    T: TryFrom<u32>,
{
    let text = value(path)?;
    let digits = text.strip_prefix("0x").unwrap_or(&text);

    T::try_from(u32::from_str_radix(digits, 16).ok()?).ok()
}

/// Names and paths in a folder, sorted by name. `None` when it cannot be read.
pub fn entries(dir: &Path) -> Option<Vec<(String, PathBuf)>> {
    let mut found: Vec<_> = fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| {
            (
                entry.file_name().to_string_lossy().into_owned(),
                entry.path(),
            )
        })
        .collect();

    found.sort();
    Some(found)
}
