use drakeflake_open::Section;

use crate::hit::Hit;
use crate::index::{Entry, Kind, SearchIndex, Strength};

pub const MIN_LETTERS: usize = 3;

/// Entries of one kind follow each other, and the kinds alternate.
const STEP: f64 = 0.02;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Scope {
    Everything,
    Options,
}

/// A text that starts with `nix` or `nixopt` asks for our results, so weak ones count too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Query<'a> {
    words: &'a str,
    scope: Scope,
    strength: Strength,
}

struct Limits {
    pages: usize,
    options: usize,
    packages: usize,
    /// Orders our group among those of the other runners, from 0 to 100.
    group: i32,
    /// The relevance of the best result, from 0 to 1.
    best: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    pub hit: Hit,
    pub title: String,
    pub subtext: String,
    pub group: i32,
    pub relevance: f64,
}

impl<'a> From<&'a str> for Query<'a> {
    fn from(text: &'a str) -> Self {
        let text = text.trim();

        let asked = text
            .split_once(char::is_whitespace)
            .and_then(|(first, rest)| {
                let scope = match first.to_lowercase().as_str() {
                    "nix" => Scope::Everything,
                    "nixopt" => Scope::Options,
                    _ => return None,
                };

                Some(Self {
                    words: rest.trim(),
                    scope,
                    strength: Strength::Any,
                })
            });

        asked.unwrap_or(Self {
            words: text,
            scope: Scope::Everything,
            strength: Strength::Strong,
        })
    }
}

impl From<Strength> for Limits {
    fn from(strength: Strength) -> Self {
        match strength {
            Strength::Any => Self {
                pages: 3,
                options: 8,
                packages: 8,
                group: 100,
                best: 1.0,
            },
            Strength::Strong => Self {
                pages: 1,
                options: 2,
                packages: 3,
                group: 30,
                best: 0.3,
            },
        }
    }
}

impl Limits {
    /// `behind` puts a kind after the others at the same place.
    fn relevance(&self, place: usize, behind: f64) -> f64 {
        let place = u32::try_from(place).map_or(f64::MAX, f64::from);

        STEP.mul_add(-(place + behind), self.best).max(0.0)
    }
}

/// `pages` are those the window can show.
pub fn find(index: &SearchIndex, pages: impl Iterator<Item = Section>, text: &str) -> Vec<Found> {
    let Query {
        words,
        scope,
        strength,
    } = Query::from(text);

    if strength == Strength::Strong && words.chars().count() < MIN_LETTERS {
        return Vec::new();
    }

    let limits = Limits::from(strength);

    let entries = |kind, limit, behind| {
        index
            .search(kind, words, strength)
            .take(limit)
            .enumerate()
            .filter_map(move |(place, entry)| Some((place, behind, entry.id.parse().ok()?, entry)))
    };

    let options = entries(Kind::Option, limits.options, 0.5_f64);

    let options = options.chain(match scope {
        Scope::Everything => entries(Kind::Package, limits.packages, 0.25_f64),
        Scope::Options => entries(Kind::Package, 0, 0.25_f64),
    });

    let mut found: Vec<Found> = options
        .map(|(place, behind, hit, entry)| Found {
            title: entry.title.to_owned(),
            subtext: subtext(&hit, &entry),
            hit,
            group: limits.group,
            relevance: limits.relevance(place, behind),
        })
        .collect();

    if scope == Scope::Everything {
        found.extend(
            pages
                .filter(|page| is_wanted(*page, words, strength))
                .take(limits.pages)
                .enumerate()
                .map(|(place, page)| Found {
                    hit: Hit::Page(page),
                    title: page.title().to_owned(),
                    subtext: "Page of DrakeFlake".to_owned(),
                    group: limits.group,
                    relevance: limits.relevance(place, 0.0),
                }),
        );
    }

    found
}

fn is_wanted(page: Section, words: &str, strength: Strength) -> bool {
    let title = page.title().to_lowercase();
    let words = words.to_lowercase();

    match strength {
        Strength::Any => title.contains(&words),
        Strength::Strong => title.starts_with(&words),
    }
}

fn subtext(hit: &Hit, entry: &Entry<'_>) -> String {
    let owner = match hit {
        Hit::Home { user, name: _ } => format!("Home Manager of {user}"),
        Hit::Option(_) | Hit::Package(_) | Hit::Page(_) => String::new(),
    };

    [entry.detail, &owner, entry.summary]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

#[cfg(test)]
mod tests;
