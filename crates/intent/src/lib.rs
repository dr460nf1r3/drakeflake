//! What a search in the user's own words is about: recipes and hand-kept tasks. It runs nothing.

mod words;

#[cfg(test)]
mod tests;

use core::cmp::Reverse;
use std::collections::HashSet;

use serde::Deserialize;

use crate::words::{Word, stems, words_of};

const TASKS: &str = include_str!("../data/en.toml");

// A group of words says more than each of them alone, and a word of the title says little.
const TITLE_POINTS: usize = 1;
const LEAST_POINTS: usize = 2;

// One word in three is enough. The others are often about how something fails.
const LEAST_SHARE: usize = 3;

/// A goal that is answered elsewhere, found by its title and its words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub id: String,
    pub title: String,
    pub words: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Target<'a> {
    Recipe(&'a str),
    Option(&'a str),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit<'a> {
    pub target: Target<'a>,
    /// The title of the recipe or the task.
    pub title: &'a str,
    /// The typed words that led here.
    pub words: Vec<String>,
}

#[derive(Debug, Default)]
pub struct IntentSearch {
    filler: HashSet<String>,
    goals: Vec<Goal>,
}

#[derive(Debug)]
struct Goal {
    title: String,
    title_stems: Vec<String>,
    groups: Vec<Vec<String>>,
    answer: Answer,
}

#[derive(Debug)]
enum Answer {
    Recipe(String),
    Options(Vec<String>),
}

struct Match<'a> {
    goal: &'a Goal,
    words: Vec<String>,
    points: usize,
}

#[derive(Deserialize)]
struct Data {
    filler: HashSet<String>,
    task: Vec<Task>,
}

#[derive(Deserialize)]
struct Task {
    title: String,
    words: Vec<String>,
    options: Vec<String>,
}

impl IntentSearch {
    /// Of a recipe and a task that match equally well, the recipe comes first.
    pub fn new(recipes: Vec<Entry>) -> Result<Self, toml::de::Error> {
        let Data { filler, task } = toml::from_str(TASKS)?;

        let recipes = recipes
            .into_iter()
            .map(|entry| Goal::new(entry.title, &entry.words, Answer::Recipe(entry.id)));

        let tasks = task
            .into_iter()
            .map(|task| Goal::new(task.title, &task.words, Answer::Options(task.options)));

        Ok(Self {
            goals: recipes.chain(tasks).collect(),
            filler,
        })
    }

    /// What is left of a search without filler words and endings.
    #[must_use = "the words are only read"]
    pub fn stems(&self, query: &str) -> Vec<String> {
        self.meaningful(&words_of(query))
            .map(|word| word.stem.clone())
            .collect()
    }

    /// `offered` says whether an option exists on this system.
    #[must_use = "the hits are the only result"]
    pub fn find(&self, query: &str, count: usize, offered: impl Fn(&str) -> bool) -> Vec<Hit<'_>> {
        let words = words_of(query);
        let mut matches: Vec<(Match<'_>, Vec<Target<'_>>)> = self
            .goals
            .iter()
            .filter_map(|goal| {
                let found = self.matched(goal, &words)?;
                let targets = goal.targets(&offered);

                (!targets.is_empty()).then_some((found, targets))
            })
            .collect();

        matches.sort_by_key(|(found, _)| Reverse((found.words.len(), found.points)));

        // Each goal gives its best answer before one gives its second.
        let rounds = matches.iter().map(|(_, targets)| targets.len()).max();
        let mut seen = HashSet::new();

        (0..rounds.unwrap_or_default())
            .flat_map(|round| {
                matches
                    .iter()
                    .filter_map(move |(found, targets)| Some((found, *targets.get(round)?)))
            })
            .filter(|(_, target)| seen.insert(*target))
            .take(count)
            .map(|(found, target)| Hit {
                target,
                title: &found.goal.title,
                words: found.words.clone(),
            })
            .collect()
    }

    fn meaningful<'a>(&'a self, words: &'a [Word]) -> impl Iterator<Item = &'a Word> {
        words.iter().filter(|word| {
            let text = word.text.as_str();

            !self.filler.contains(text)
                && !self.filler.contains(text.strip_suffix('s').unwrap_or(text))
        })
    }

    /// Nothing when the goal covers less than a third of what was typed.
    fn matched<'a>(&self, goal: &'a Goal, words: &[Word]) -> Option<Match<'a>> {
        let typed = |stem: &String| words.iter().any(|word| word.stem == *stem);

        let groups: Vec<&Vec<String>> = goal
            .groups
            .iter()
            .filter(|group| group.iter().all(typed))
            .collect();

        let in_group = |word: &Word| groups.iter().any(|group| group.contains(&word.stem));
        let meaningful: Vec<&Word> = self.meaningful(words).collect();

        let in_title = meaningful
            .iter()
            .filter(|word| !in_group(word) && goal.title_stems.contains(&word.stem))
            .count();

        let points = groups
            .iter()
            .map(|group| group.len() * group.len() + 1)
            .sum::<usize>()
            + in_title * TITLE_POINTS;

        let covered: Vec<String> = meaningful
            .iter()
            .filter(|word| in_group(word) || goal.title_stems.contains(&word.stem))
            .map(|word| word.text.clone())
            .collect();

        (points >= LEAST_POINTS
            && !covered.is_empty()
            && covered.len() * LEAST_SHARE >= meaningful.len())
        .then_some(Match {
            goal,
            words: covered,
            points,
        })
    }
}

impl Goal {
    fn new(title: String, words: &[String], answer: Answer) -> Self {
        Self {
            title_stems: stems(&title),
            groups: words.iter().map(|group| stems(group)).collect(),
            title,
            answer,
        }
    }

    fn targets(&self, offered: impl Fn(&str) -> bool) -> Vec<Target<'_>> {
        match &self.answer {
            Answer::Recipe(id) => vec![Target::Recipe(id)],
            Answer::Options(names) => names
                .iter()
                .map(String::as_str)
                .filter(|name| offered(name))
                .map(Target::Option)
                .collect(),
        }
    }
}
