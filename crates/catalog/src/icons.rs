use std::io::{self, Read};
use std::path::Path;

use flate2::read::GzDecoder;
use tar::Archive;

const MAX_ICONS: usize = 10_000;
const MAX_ICON_BYTES: u64 = 256 * 1024;
const MAX_TOTAL_BYTES: u64 = 128 * 1024 * 1024;
const MAX_THEME_NAME: usize = 100;
const ICON_SUFFIX: &str = ".png";
const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

/// Whether `name` is a plain file name that cannot leave its folder.
#[must_use = "only checks the name"]
pub fn is_icon_name(name: &str) -> bool {
    name.strip_suffix(ICON_SUFFIX)
        .is_some_and(|stem| !stem.is_empty() && !stem.starts_with('.'))
        && name.len() <= 200
        && name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-' | '+' | '@'))
}

/// Whether `name` can only be looked up in an icon theme. `Kirigami.Icon` opens paths and addresses too.
#[must_use = "only checks the name"]
pub fn is_theme_icon_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && name.len() <= MAX_THEME_NAME
        && name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-' | '+'))
}

/// Writes the usable icons of a gzipped tar archive to `dir` and leaves out everything else.
pub fn unpack(archive: impl Read, dir: &Path) -> io::Result<usize> {
    let mut archive = Archive::new(GzDecoder::new(archive).take(MAX_TOTAL_BYTES));
    let mut written = 0;

    for entry in archive.entries()?.take(MAX_ICONS) {
        let mut entry = entry?;

        let name = entry
            .path()?
            .to_str()
            .map(|path| path.strip_prefix("./").unwrap_or(path).to_owned())
            .filter(|name| is_icon_name(name));

        let Some(name) = name
            .filter(|_| entry.header().entry_type().is_file() && entry.size() <= MAX_ICON_BYTES)
        else {
            continue;
        };

        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes)?;

        // Qt picks the decoder by the content, so a name alone is no proof.
        if bytes.starts_with(PNG_SIGNATURE) {
            std::fs::write(dir.join(name), bytes)?;
            written += 1;
        }
    }

    Ok(written)
}

#[cfg(test)]
mod tests;
