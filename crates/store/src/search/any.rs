use core::cmp::Reverse;

use super::segment_tier;

const NAME_SUBSTRING: i64 = 2;
const DESCRIPTION: i64 = 1;

// From the points of `segment_tier` to the scale above.
const TIER_SCALE: i64 = 30;

// Entries far behind the best one share a common word with it and nothing else.
const WEAKEST_SHARE: i64 = 3;

fn starts_a_word(text: &str, word: &str) -> bool {
    // `contains` is much faster, and most texts do not hold the word.
    text.contains(word)
        && text.match_indices(word).any(|(at, _)| {
            text.get(..at)
                .is_some_and(|before| !before.ends_with(char::is_alphanumeric))
        })
}

fn strength(word: &str, name: &str, description: &str) -> Option<i64> {
    segment_tier(name, word)
        .map(|tier| tier / TIER_SCALE)
        .or_else(|| name.contains(word).then_some(NAME_SUBSTRING))
        .or_else(|| starts_a_word(description, word).then_some(DESCRIPTION))
}

/// The entries that hold one of the words. A word that few entries hold counts more.
#[must_use = "the ranked matches are the only result"]
pub fn rank_any<'a>(
    words: &[String],
    entries: impl Iterator<Item = (usize, &'a str, &'a str)>,
) -> Vec<usize> {
    let mut scored: Vec<(i64, usize, &str, &str)> = entries
        .map(|(index, name, description)| (0, index, name, description))
        .collect();

    for word in words {
        let found: Vec<Option<i64>> = scored
            .iter()
            .map(|(_, _, name, description)| strength(word, name, description))
            .collect();

        let holders = found.iter().flatten().count().max(1);

        // "services" is in most names, so it says nothing.
        if holders * 2 > scored.len() {
            continue;
        }

        let rarity = i64::from((scored.len() / holders).ilog2()) + 1;

        for (entry, points) in scored.iter_mut().zip(found) {
            entry.0 += points.unwrap_or_default() * rarity;
        }
    }

    let best = scored.iter().map(|entry| entry.0).max().unwrap_or_default();

    scored.retain(|entry| entry.0 > 0 && entry.0 * WEAKEST_SHARE >= best);
    scored.sort_by_key(|&(points, index, name, _)| (Reverse(points), name.len(), index));
    scored.into_iter().map(|(_, index, ..)| index).collect()
}
