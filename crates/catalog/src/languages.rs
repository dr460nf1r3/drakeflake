use serde::{Deserialize, Serialize};

const ENGLISH: &str = "en";

/// The languages of the user, the preferred one first.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Languages(Vec<String>);

impl Languages {
    #[must_use = "only builds the list"]
    pub fn new(tags: &[String]) -> Self {
        Self(tags.iter().map(|tag| normal(tag)).collect())
    }

    /// Lower is better. `None` for a language the user does not read. Text without a tag is English.
    pub(crate) fn rank(&self, tag: Option<&str>) -> Option<usize> {
        let position = |wanted: &str| self.0.iter().position(|known| known == wanted);

        tag.map(normal).filter(|tag| tag != ENGLISH).map_or_else(
            || Some(position(ENGLISH).unwrap_or(self.0.len())),
            |tag| position(&tag),
        )
    }
}

fn normal(tag: &str) -> String {
    tag.replace('_', "-").to_ascii_lowercase()
}
