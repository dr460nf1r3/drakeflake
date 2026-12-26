use std::sync::LazyLock;

use drakeflake_intent::{Entry, Hit, IntentSearch, Target};
use drakeflake_store::OptionDecl;
use serde::Serialize;

use super::{OptionModel, View};

pub(super) static INTENT: LazyLock<IntentSearch> = LazyLock::new(|| {
    IntentSearch::new(recipes()).unwrap_or_else(|error| {
        log::error!("the list of tasks cannot be read: {error}");
        IntentSearch::default()
    })
});

#[derive(Serialize)]
pub(super) struct RelatedHit {
    kind: &'static str,
    /// The full name of an option, or the id of a recipe.
    target: String,
    /// The name as the page shows it. Empty for a recipe.
    label: String,
    title: String,
    words: Vec<String>,
}

impl RelatedHit {
    fn new(hit: Hit<'_>, prefix: &str) -> Self {
        let (kind, target, label) = match hit.target {
            Target::Recipe(id) => ("recipe", id.to_owned(), ""),
            Target::Option(name) => ("option", format!("{prefix}{name}"), name),
        };

        Self {
            kind,
            target,
            label: label.to_owned(),
            title: hit.title.to_owned(),
            words: hit.words,
        }
    }
}

impl OptionModel {
    /// Holds recipes that cannot be used here too. The pages know those from `RecipesModel`.
    pub(super) fn related_hits(
        &self,
        intent: &IntentSearch,
        query: &str,
        count: usize,
    ) -> Vec<RelatedHit> {
        let prefix = self.name_prefix();

        intent
            .find(query, count, |name| {
                self.index.get(&format!("{prefix}{name}")).is_some()
            })
            .into_iter()
            .map(|hit| RelatedHit::new(hit, prefix))
            .collect()
    }

    /// The matches in the index, and whether they hold only some of the words.
    pub(super) fn matches_of(
        &self,
        query: &str,
        concrete: &[OptionDecl],
        keep: impl Fn(&OptionDecl) -> bool,
    ) -> (Vec<usize>, bool) {
        let exact = self.index.search(query, &keep);

        if !exact.is_empty()
            || !concrete.is_empty()
            || !matches!(self.view, View::Search | View::Home)
        {
            return (exact, false);
        }

        let some = self.index.search_any(&INTENT.stems(query), keep);
        let any_word = !some.is_empty();

        (some, any_word)
    }
}

fn recipes() -> Vec<Entry> {
    drakeflake_recipes::recipes()
        .iter()
        .map(|recipe| Entry {
            id: recipe.id.clone(),
            title: recipe.title.clone(),
            words: recipe
                .keywords
                .split_whitespace()
                .map(str::to_owned)
                .collect(),
        })
        .collect()
}

#[cfg(test)]
mod tests;
