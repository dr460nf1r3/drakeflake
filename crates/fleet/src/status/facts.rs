use serde::Deserialize;

const MAX_TEXT_CHARS: usize = 200;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct VersionJson {
    pub configuration_revision: Option<String>,
    pub nixpkgs_revision: Option<String>,
    pub nixos_version: Option<String>,
}

impl VersionJson {
    pub fn read(line: &str) -> Self {
        let read: Self = serde_json::from_str(line.trim()).unwrap_or_default();
        let tidy = |text: Option<String>| clean(text.as_deref()?);

        Self {
            configuration_revision: tidy(read.configuration_revision),
            nixpkgs_revision: tidy(read.nixpkgs_revision),
            nixos_version: tidy(read.nixos_version),
        }
    }
}

/// `df -P / /nix`: a header, then one line per argument in that order.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Df {
    pub root: Option<u64>,
    pub nix: Option<u64>,
}

impl Df {
    pub fn read(lines: &[&str]) -> Self {
        let mut free = lines
            .iter()
            .skip(1)
            .map(|line| line.split_whitespace().nth(3)?.parse().ok());

        Self {
            root: free.next().flatten(),
            nix: free.next().flatten(),
        }
    }
}

/// Node text as one plain line, cut so a hostile node cannot flood the page.
pub fn clean(line: &str) -> Option<String> {
    let text: String = without_escapes(line)
        .trim()
        .chars()
        .filter(|ch| !ch.is_control())
        .take(MAX_TEXT_CHARS)
        .collect();

    (!text.is_empty()).then_some(text)
}

/// Drops whole `ESC [ … <letter>` sequences, whose visible part would stay in the text.
fn without_escapes(line: &str) -> String {
    let mut parts = line.split("\u{1b}[");
    let first = parts.next().unwrap_or_default();

    core::iter::once(first)
        .chain(parts.map(|part| {
            let end = part.trim_start_matches(|ch| (' '..='?').contains(&ch));
            end.strip_prefix(|ch| ('@'..='~').contains(&ch))
                .unwrap_or(end)
        }))
        .collect()
}

/// `/proc/uptime` starts with the seconds since boot, with a fraction.
pub fn uptime(line: &str) -> Option<u64> {
    let seconds = line.split_whitespace().next()?;
    let whole = seconds.split_once('.').map_or(seconds, |(whole, _)| whole);

    whole.parse().ok()
}
