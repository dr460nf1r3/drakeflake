use std::collections::HashSet;

use crate::{Data, Entry, IntentSearch, TASKS, Target, stems};

fn tasks() -> IntentSearch {
    IntentSearch::new(Vec::new()).unwrap()
}

fn options(search: &IntentSearch, query: &str) -> Vec<String> {
    search
        .find(query, 3, |_| true)
        .into_iter()
        .map(|hit| match hit.target {
            Target::Recipe(id) => format!("recipe {id}"),
            Target::Option(name) => name.to_owned(),
        })
        .collect()
}

fn recipe(id: &str, title: &str, words: &[&str]) -> Entry {
    Entry {
        id: id.to_owned(),
        title: title.to_owned(),
        words: words.iter().map(|word| (*word).to_owned()).collect(),
    }
}

#[test]
fn a_plain_goal_leads_to_its_options() {
    let search = tasks();
    let hits = search.find("make my laptop battery last longer", 3, |_| true);

    assert_eq!(hits[0].title, "Make the battery last longer");
    assert_eq!(
        hits[0].target,
        Target::Option("services.power-profiles-daemon.enable")
    );
    assert_eq!(hits[0].words, ["battery", "last", "longer"]);
    assert_eq!(hits.len(), 3);
}

#[test]
fn a_missing_option_is_never_a_hit() {
    let search = tasks();

    let only_tlp = search.find("battery", 3, |name| name == "services.tlp.enable");
    assert_eq!(only_tlp.len(), 1);
    assert_eq!(search.find("battery", 3, |_| false), Vec::new());
}

#[test]
fn some_words_alone_say_nothing() {
    let search = tasks();

    for query in [
        "",
        "how to",
        "last",
        "zz-no-such-word",
        "services.example.enable",
    ] {
        assert_eq!(options(&search, query), [""; 0], "{query:?}");
    }
}

#[test]
fn an_option_name_finds_its_task() {
    assert_eq!(
        options(&tasks(), "programs.steam")[0],
        "programs.steam.enable"
    );
}

#[test]
fn a_recipe_comes_before_a_task_that_matches_as_well() {
    let search = IntentSearch::new(vec![
        recipe(
            "battery",
            "Make my laptop battery last longer",
            &["battery"],
        ),
        recipe("steam", "Play my Steam games", &["steam"]),
    ])
    .unwrap();

    let found = options(&search, "battery");
    assert_eq!(found[0], "recipe battery");
    assert_eq!(found[1], "services.power-profiles-daemon.enable");
}

#[test]
fn a_recipe_is_found_by_two_words_of_its_title_and_not_by_one() {
    let search = IntentSearch::new(vec![recipe(
        "calls",
        "Hold quokka meetings over zeppelin",
        &[],
    )])
    .unwrap();

    assert_eq!(options(&search, "quokka zeppelins"), ["recipe calls"]);
    assert_eq!(options(&search, "quokka"), [""; 0]);
}

#[test]
fn endings_make_no_difference() {
    for forms in [
        &["game", "games"][..],
        &["charge", "charges", "charging", "charged"],
        &["battery", "batteries"],
        &["print", "printing", "Print's"],
        &["movie", "movies"],
    ] {
        let found: HashSet<Vec<String>> = forms.iter().map(|form| stems(form)).collect();
        assert_eq!(found.len(), 1, "{found:?}");
    }

    assert_eq!(stems("status bus dns-sd"), ["status", "bus", "dns", "sd"]);
}

#[test]
fn filler_words_are_left_out() {
    assert_eq!(
        tasks().stems("How do I make my printers work?"),
        ["printer"]
    );
}

#[test]
fn every_group_of_words_can_be_found() {
    let search = tasks();
    let data: Data = toml::from_str(TASKS).unwrap();

    for task in &data.task {
        for group in &task.words {
            assert_ne!(search.stems(group), [""; 0], "{group:?} is filler only");
        }
    }
}
