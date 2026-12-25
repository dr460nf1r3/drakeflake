//! All names in one text with their positions, which loads in a few milliseconds.

use core::fmt::Write as _;
use core::ops::Range;

use drakeflake_store::rank;

use crate::hit::Hit;

const HEADER: &str = "drakeflake-krunner 1 ";
const DETAIL_WIDTH: usize = 60;
const SUMMARY_WIDTH: usize = 160;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Option,
    Package,
}

/// `Strong` leaves out what matches only in the middle of a name or in the description.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strength {
    Any,
    Strong,
}

#[derive(Debug)]
struct Row {
    kind: Kind,
    id: Range<usize>,
    /// The name without the part that every option of a Home Manager user starts with.
    title: Range<usize>,
    detail: Range<usize>,
    summary: Range<usize>,
}

/// One line for each entry: ID, value or version, and description, with tabs between them.
#[derive(Debug)]
pub struct SearchText(String);

#[derive(Debug)]
pub struct SearchIndex {
    text: String,
    /// Only ASCII letters change, so the positions of `text` fit.
    lower: String,
    rows: Vec<Row>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub detail: &'a str,
    pub summary: &'a str,
}

impl SearchText {
    pub fn new(stamp: &str) -> Self {
        Self(format!("{HEADER}{stamp}\n"))
    }

    pub fn push(&mut self, hit: &Hit, detail: &str, summary: &str) {
        // Writing to a String cannot fail.
        _ = writeln!(
            self.0,
            "{hit}\t{}\t{}",
            one_line(detail, DETAIL_WIDTH),
            one_line(summary, SUMMARY_WIDTH)
        );
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn into_index(self) -> Option<SearchIndex> {
        SearchIndex::parse(self.0)
    }
}

impl SearchIndex {
    /// `None` for a text of another version.
    pub fn parse(text: String) -> Option<Self> {
        let mut lines = text.split_inclusive('\n');
        let first = lines.next()?;
        first.strip_prefix(HEADER)?;

        let mut start = first.len();
        let mut rows = Vec::new();

        for line in lines {
            rows.extend(row(line.trim_end_matches('\n'), start));
            start += line.len();
        }

        Some(Self {
            lower: text.to_ascii_lowercase(),
            text,
            rows,
        })
    }

    pub fn stamp(&self) -> &str {
        self.text
            .lines()
            .next()
            .and_then(|line| line.strip_prefix(HEADER))
            .unwrap_or_default()
    }

    pub const fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn search(
        &self,
        kind: Kind,
        words: &str,
        strength: Strength,
    ) -> impl Iterator<Item = Entry<'_>> {
        let wanted = words.trim().to_lowercase();

        rank(&wanted, self.rows.len(), |at| {
            let row = self.rows.get(at).filter(|row| row.kind == kind)?;
            let title = self.lower.get(row.title.clone())?;

            match strength {
                Strength::Any => Some((title, self.lower.get(row.summary.clone())?)),
                Strength::Strong => is_strong(kind, title, &wanted).then_some((title, "")),
            }
        })
        .into_iter()
        .filter_map(|at| self.entry(self.rows.get(at)?))
    }

    fn entry(&self, row: &Row) -> Option<Entry<'_>> {
        Some(Entry {
            id: self.text.get(row.id.clone())?,
            title: self.text.get(row.title.clone())?,
            detail: self.text.get(row.detail.clone())?,
            summary: self.text.get(row.summary.clone())?,
        })
    }
}

fn row(line: &str, start: usize) -> Option<Row> {
    let (id, rest) = line.split_once('\t')?;
    let (detail, _) = rest.split_once('\t')?;
    let (kind, name) = id.split_once(':')?;

    let (kind, title) = match kind {
        "option" => (Kind::Option, name),
        "package" => (Kind::Package, name),
        "home" => {
            let (user, name) = name.split_once(':')?;
            (Kind::Option, without_user(user, name))
        }
        _ => return None,
    };

    let id_end = start + id.len();
    let detail_end = id_end + 1 + detail.len();

    Some(Row {
        kind,
        id: start..id_end,
        title: id_end - title.len()..id_end,
        detail: id_end + 1..detail_end,
        summary: detail_end + 1..start + line.len(),
    })
}

fn without_user<'a>(user: &str, name: &'a str) -> &'a str {
    name.strip_prefix("home-manager.users.")
        .and_then(|rest| rest.strip_prefix(user)?.strip_prefix('.'))
        .unwrap_or(name)
}

fn is_strong(kind: Kind, title: &str, wanted: &str) -> bool {
    match kind {
        Kind::Option if wanted.contains('.') => title.starts_with(wanted),
        Kind::Option => title.split('.').any(|part| part == wanted),
        Kind::Package => title
            .rsplit('.')
            .next()
            .is_some_and(|last| last.starts_with(wanted)),
    }
}

/// Control characters become spaces, since the text comes from packages and modules.
fn one_line(text: &str, width: usize) -> String {
    let words: Vec<&str> = text
        .split(|ch: char| ch.is_whitespace() || ch.is_control())
        .filter(|word| !word.is_empty())
        .collect();

    let flat = words.join(" ");

    match flat.char_indices().nth(width) {
        Some((cut, _)) => format!("{}…", flat.get(..cut).unwrap_or_default()),
        None => flat,
    }
}

#[cfg(test)]
mod tests;
