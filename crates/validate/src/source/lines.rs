use super::Site;

/// Line starts found once, so placing many hits in one file costs a search each instead of a scan.
pub struct LineIndex<'a> {
    text: &'a str,
    starts: Vec<usize>,
}

impl<'a> LineIndex<'a> {
    pub fn new(text: &'a str) -> Self {
        let starts = core::iter::once(0)
            .chain(text.match_indices('\n').map(|(at, _)| at + 1))
            .collect();

        Self { text, starts }
    }

    /// An offset past the end or inside a character counts as the end of the text.
    pub fn site(&self, offset: usize) -> Site {
        let end = if self.text.is_char_boundary(offset) {
            offset
        } else {
            self.text.len()
        };

        let line = self.starts.partition_point(|start| *start <= end);
        let start = line
            .checked_sub(1)
            .and_then(|index| self.starts.get(index))
            .copied()
            .unwrap_or(0);

        let column = self
            .text
            .get(start..end)
            .map_or(0, |part| part.chars().count())
            + 1;

        Site { line, column }
    }
}
