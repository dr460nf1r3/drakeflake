mod guide;
#[cfg(test)]
mod tests;

use std::path::PathBuf;

use guide::{Entry, Page};
use qtbridge::qobject;
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GuideError {
    NotAPage,
    Unreadable,
}

#[derive(Serialize)]
struct Contents {
    entries: Vec<Entry>,
    error: &'static str,
}

#[derive(Serialize)]
struct ShownPage {
    #[serde(flatten)]
    page: Page,
    error: &'static str,
}

// The path stays in the log, so the page only shows these fixed texts.
impl GuideError {
    const fn text(self) -> &'static str {
        match self {
            Self::NotAPage => "it is not a page of the guide",
            Self::Unreadable => "the file is missing or unreadable",
        }
    }
}

impl ShownPage {
    const fn failed(file: String, error: GuideError) -> Self {
        Self {
            page: Page {
                file,
                title: String::new(),
                blocks: Vec::new(),
            },
            error: error.text(),
        }
    }
}

/// Read from disk per call so an edit to `docs/src` shows without a rebuild.
#[derive(Default)]
pub struct DocsModel {
    dir: PathBuf,
}

impl DocsModel {
    pub fn new() -> Self {
        Self { dir: guide::dir() }
    }

    #[cfg(test)]
    pub const fn at(dir: PathBuf) -> Self {
        Self { dir }
    }

    fn read(&self, file: &str) -> Result<String, GuideError> {
        let path = self.dir.join(file);
        std::fs::read_to_string(&path).map_err(|err| {
            log::warn!("cannot read the guide page {}: {err}", path.display());
            GuideError::Unreadable
        })
    }
}

#[qobject]
impl DocsModel {
    #[qslot]
    pub fn contents(&self) -> Value {
        let contents = match self.read("SUMMARY.md") {
            Ok(summary) => Contents {
                entries: guide::contents(&summary),
                error: "",
            },
            Err(error) => Contents {
                entries: Vec::new(),
                error: error.text(),
            },
        };

        json!(contents)
    }

    #[qslot]
    pub fn matches(&self, query: String) -> Vec<String> {
        let query = query.to_lowercase();

        guide::contents(&self.read("SUMMARY.md").unwrap_or_default())
            .into_iter()
            .map(|entry| entry.file)
            .filter(|file| {
                self.read(file).is_ok_and(|text| {
                    let text = text.to_lowercase();
                    query.split_whitespace().all(|word| text.contains(word))
                })
            })
            .collect()
    }

    #[qslot]
    pub fn page(&self, file: String) -> Value {
        if !guide::is_page_name(&file) {
            log::warn!("not a guide page: {file:?}");
            return json!(ShownPage::failed(file, GuideError::NotAPage));
        }

        let shown = match self.read(&file) {
            Ok(markdown) => ShownPage {
                page: guide::page(&file, &markdown, &self.dir),
                error: "",
            },
            Err(error) => ShownPage::failed(file, error),
        };

        json!(shown)
    }
}
