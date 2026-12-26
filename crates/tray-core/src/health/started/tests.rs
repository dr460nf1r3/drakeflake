use core::cell::RefCell;

use super::*;
use crate::health::{Health, report_health};

fn start() -> OlderStart {
    OlderStart {
        generation: 41,
        system: "/nix/store/old".into(),
        default_generation: 42,
        default_system: "/nix/store/new".into(),
    }
}

#[test]
fn the_question_names_both_generations_and_no_culprit() {
    let shown = RefCell::new(Vec::new());
    ask(&start(), &|summary, body| {
        shown.borrow_mut().push(format!("{summary}: {body}"));
    });

    assert_eq!(
        *shown.borrow(),
        [
            "An older generation was started: This machine started generation 41, the default is 42. Open DrakeFlake → Generations to keep it or to undo the last save."
        ]
    );
}

#[test]
fn the_menu_names_it_and_the_icon_stays() {
    let health = Health {
        older_start: Some(start()),
        ..Health::default()
    };

    assert_eq!(
        health.notes(),
        ["Generation 41 was started, the default is 42"]
    );
    assert!(!health.needs_attention());
}

#[test]
fn an_older_start_that_was_reported_is_not_reported_again() {
    let health = Health {
        older_start: Some(start()),
        ..Health::default()
    };

    report_health(&health, &health, |summary, _| panic!("{summary}"));
}
