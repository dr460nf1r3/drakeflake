use crate::clean::clean_line;

/// Nix indents everything it writes below `error:` by this much.
const INDENT: usize = 7;

const MARK: &str = "error:";

/// Lix lists the derivations of a trace after the error.
const TRACE_NOTE: &str = "note: trace involved the following derivations:";

/// `file` is as Nix prints it: a store path, a folder or a name such as `«string»`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub file: String,
    pub line: usize,
}

/// One top level error, without the trace above its last `error:`.
#[derive(Debug)]
pub struct Message<'a> {
    text: Vec<&'a str>,
    at: Option<At<'a>>,
}

#[derive(Debug)]
struct At<'a> {
    place: Place,
    excerpt: Vec<&'a str>,
}

impl<'a> Message<'a> {
    fn new(block: &'a [String]) -> Option<Self> {
        let start = block
            .iter()
            .rposition(|line| line.trim_start().starts_with(MARK))?;

        let mut lines = block.iter().skip(start);
        let head = lines.next()?.trim_start().strip_prefix(MARK)?.trim_start();

        let body: Vec<&'a str> = lines
            .take_while(|line| !line.trim_start().starts_with(TRACE_NOTE))
            .map(|line| outdent(line))
            .collect();

        let position = body.iter().position(|line| place_of(line).is_some());
        let (told, rest) = body.split_at(position.unwrap_or(body.len()));

        let at = rest.split_first().and_then(|(line, excerpt)| {
            Some(At {
                place: place_of(line)?,
                excerpt: excerpt.to_vec(),
            })
        });

        let text = core::iter::once(head)
            .chain(told.iter().copied())
            .skip_while(|line| line.is_empty())
            .collect();

        Some(Self { text, at })
    }

    pub fn head(&self) -> &'a str {
        self.text.first().copied().unwrap_or("")
    }

    pub fn text(&self) -> &[&'a str] {
        &self.text
    }

    pub fn place(&self) -> Option<Place> {
        self.at.as_ref().map(|at| at.place.clone())
    }

    /// The source line that the position points at.
    pub fn source(&self) -> &'a str {
        self.at
            .as_ref()
            .and_then(|at| {
                let number = format!("{}|", at.place.line);

                at.excerpt
                    .iter()
                    .find_map(|line| line.trim_start().strip_prefix(&number))
            })
            .unwrap_or("")
    }

    /// Everything that is not blank.
    pub fn lines(&self) -> impl Iterator<Item = String> {
        let position = self.at.iter().map(|at| at.place.to_string());
        let excerpt = self.at.iter().flat_map(|at| &at.excerpt);

        self.text
            .iter()
            .map(|line| (*line).to_owned())
            .chain(position)
            .chain(excerpt.map(|line| (*line).to_owned()))
            .filter(|line| !line.trim().is_empty())
    }
}

impl core::fmt::Display for Place {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "at {}:{}", self.file, self.line)
    }
}

/// An error starts at the margin and goes on over blank and indented lines.
pub fn messages(lines: &[String]) -> Vec<Message<'_>> {
    let mut found = Vec::new();
    let mut rest = lines;

    while let Some(start) = rest.iter().position(|line| line.starts_with(MARK)) {
        let (_, tail) = rest.split_at(start);
        let more = tail
            .iter()
            .skip(1)
            .take_while(|line| line.is_empty() || line.starts_with(' '))
            .count();

        let (block, after) = tail.split_at(more.saturating_add(1));
        found.extend(Message::new(block));
        rest = after;
    }

    found
}

/// The positions of a trace, from the outermost to the one that failed.
#[must_use = "only reads the output"]
pub fn places(output: &str) -> Vec<Place> {
    output
        .lines()
        .filter_map(|line| place_of(clean_line(line).trim_start()))
        .collect()
}

fn outdent(line: &str) -> &str {
    let spaces = line.bytes().take_while(|byte| *byte == b' ').count();
    line.get(spaces.min(INDENT)..).unwrap_or(line)
}

fn place_of(line: &str) -> Option<Place> {
    let position = line.strip_prefix("at ")?.strip_suffix(':')?;
    let (rest, column) = position.rsplit_once(':')?;
    let (file, number) = rest.rsplit_once(':')?;

    column.parse::<usize>().ok()?;

    Some(Place {
        file: file.to_owned(),
        line: number.parse().ok()?,
    })
}
