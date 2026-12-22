//! The release after the one an input follows.

use super::{InputKind, LockedInput};

/// The number of the next release and the reference that follows it. `None` for rolling branches.
pub fn next_release(input: &LockedInput) -> Option<(String, String)> {
    if let Some((base, branch)) = input.pin_base.as_ref().zip(input.reference.as_deref()) {
        let (release, branch) = bump(branch)?;
        return Some((release, format!("{base}/{branch}")));
    }

    (input.kind == InputKind::Tarball)
        .then_some(input.remote.as_deref())
        .flatten()
        .and_then(bump)
}

#[must_use = "only reads the inputs"]
pub fn next_release_of(inputs: &[LockedInput]) -> Option<String> {
    inputs
        .iter()
        .find_map(next_release)
        .map(|(release, _)| release)
}

/// `nixos-25.11-small` gives `26.05` and `nixos-26.05-small`.
fn bump(text: &str) -> Option<(String, String)> {
    text.match_indices('-').find_map(|(dash, _)| {
        let (before, rest) = text.split_at_checked(dash + 1)?;
        let (release, after) = rest.split_at_checked(5)?;

        if after.starts_with(|next: char| next.is_ascii_digit()) {
            return None;
        }

        let (year, month) = release.split_once('.')?;
        let number: u8 = (year.len() == 2).then(|| year.parse().ok())??;

        let next = match month {
            "05" => format!("{number:02}.11"),
            "11" => format!("{:02}.05", number.checked_add(1)?),
            _ => return None,
        };

        let moved = format!("{before}{next}{after}");
        Some((next, moved))
    })
}

#[cfg(test)]
mod tests;
