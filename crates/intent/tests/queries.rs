//! How many searches in the user's own words show something useful in the first five rows.
//!
//! The full count needs an option index, so it does not run by itself:
//!
//! ```sh
//! DRAKEFLAKE_OPTIONS=options.json cargo test --release -p drakeflake-intent -- --ignored --nocapture
//! ```
//!
//! Both counts read `queries.toml`, or the file that `DRAKEFLAKE_QUERIES` names.

use core::str::FromStr as _;
use core::time::Duration;
use std::time::Instant;

use drakeflake_intent::{IntentSearch, Target};
use drakeflake_store::OptionIndex;
use serde::Deserialize;

const SHOWN: usize = 5;
const HITS: usize = 3;
const PERCENT_WANTED: usize = 70;

// Without an index only the tasks can answer.
const PERCENT_BY_TASK: usize = 60;

#[derive(Deserialize)]
struct Queries {
    query: Vec<Query>,
}

#[derive(Deserialize)]
struct Query {
    text: String,
    useful: Vec<String>,
}

impl Query {
    fn is_answered_by(&self, names: &[String]) -> bool {
        names.iter().take(SHOWN).any(|name| {
            self.useful.iter().any(|useful| {
                name.strip_prefix(useful.as_str())
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
            })
        })
    }
}

fn queries_file() -> String {
    std::env::var("DRAKEFLAKE_QUERIES").unwrap_or_else(|_unset| {
        concat!(env!("CARGO_MANIFEST_DIR"), "/tests/queries.toml").to_owned()
    })
}

fn by_task(intent: &IntentSearch, query: &str, offered: impl Fn(&str) -> bool) -> Vec<String> {
    intent
        .find(query, HITS, offered)
        .into_iter()
        .map(|hit| match hit.target {
            Target::Recipe(id) => id.to_owned(),
            Target::Option(name) => name.to_owned(),
        })
        .collect()
}

fn names(index: &OptionIndex, found: &[usize]) -> Vec<String> {
    found
        .iter()
        .take(SHOWN)
        .filter_map(|position| Some(index.entry(*position)?.name.to_string()))
        .collect()
}

#[test]
fn the_tasks_answer_most_queries() {
    let intent = IntentSearch::new(Vec::new()).unwrap();
    let text = std::fs::read_to_string(queries_file()).unwrap();
    let queries = toml::from_str::<Queries>(&text).unwrap().query;

    let missed: Vec<&str> = queries
        .iter()
        .filter(|query| !query.is_answered_by(&by_task(&intent, &query.text, |_| true)))
        .map(|query| query.text.as_str())
        .collect();

    assert!(
        missed.len() * 100 <= queries.len() * (100 - PERCENT_BY_TASK),
        "{} of {} queries lead to no useful task: {missed:#?}",
        missed.len(),
        queries.len()
    );
}

#[test]
#[ignore = "needs DRAKEFLAKE_OPTIONS, the option index of a system"]
fn enough_queries_show_something_useful() {
    let file = std::env::var("DRAKEFLAKE_OPTIONS").unwrap();
    let index = OptionIndex::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
    let intent = IntentSearch::new(Vec::new()).unwrap();
    let text = std::fs::read_to_string(queries_file()).unwrap();
    let queries = toml::from_str::<Queries>(&text).unwrap().query;

    let (mut as_typed, mut with_any_word, mut shown) = (0_usize, 0_usize, 0_usize);
    let mut slowest = Duration::ZERO;

    for query in &queries {
        let exact = index.search(&query.text, |option| !option.templated);

        let started = Instant::now();
        let any = index.search_any(&intent.stems(&query.text), |option| !option.templated);
        slowest = slowest.max(started.elapsed());

        let found = names(&index, if exact.is_empty() { &any } else { &exact });
        let mut page = by_task(&intent, &query.text, |name| index.get(name).is_some());
        page.extend(found.iter().cloned());

        as_typed += usize::from(query.is_answered_by(&names(&index, &exact)));
        with_any_word += usize::from(query.is_answered_by(&found));

        if query.is_answered_by(&page) {
            shown += 1;
        } else {
            println!("missed {:?}: {page:?}", query.text);
        }
    }

    println!(
        "{} options, {} queries. Useful in the first {SHOWN}: {as_typed} as typed, {with_any_word} \
         with any word, {shown} with tasks. Slowest any-word search: {slowest:?}",
        index.len(),
        queries.len()
    );

    assert!(
        shown * 100 >= queries.len() * PERCENT_WANTED,
        "{shown} of {} queries show something useful",
        queries.len()
    );
}
