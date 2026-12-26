mod recorded;

use drakeflake_flake::{OptionSource, UnitDefinition};
use drakeflake_units::{Cursor, Cut, Entries, Journal, Shown};

use super::*;
use crate::hub::Unanswered;
use crate::hub::units::{Definition, Listing, Origin, Watched};

fn unit(name: &str, active: &str, sub: &str) -> (Manager, Unit) {
    (
        Manager::System,
        Unit {
            name: name.parse().unwrap(),
            active: active.to_owned(),
            sub: sub.to_owned(),
            description: format!("About {name}"),
        },
    )
}

fn key(name: &str) -> UnitKey {
    parse_key(&format!("system:{name}")).unwrap()
}

fn listing() -> Listing {
    Listing {
        here: true,
        units: vec![
            unit("dbus.service", "active", "running"),
            unit("nginx.service", "active", "running"),
            unit("loop.service", "activating", "auto-restart"),
            unit("home.mount", "active", "mounted"),
        ],
        installed: Some(vec![key("backup.service"), key("nginx.service")]),
    }
}

fn definitions(names: &[&str]) -> Definitions {
    names
        .iter()
        .map(|name| Definition {
            tree: OptionSource::System,
            found: UnitDefinition {
                kind: "service".to_owned(),
                name: (*name).to_owned(),
                user: false,
                file: "/nix/store/x-source/a.nix".to_owned(),
                own: false,
            },
        })
        .collect::<Vec<_>>()
        .into()
}

fn loaded() -> UnitsModel {
    let mut model = UnitsModel::default();

    let listed = model.listing.pretend((), Ok(listing()));
    model.handle(UnitsMsg::Listed(listed));

    let defined = model
        .defining
        .pretend((), Ok(definitions(&["nginx", "backup"])));

    model.handle(UnitsMsg::Defined(defined));

    model.refresh();
    model
}

fn units(model: &UnitsModel) -> Vec<&str> {
    model.rows.iter().map(|row| row.unit.as_str()).collect()
}

/// Opens a unit and answers the first question about it.
fn open(model: &mut UnitsModel, log: Option<Journal>) {
    model.opened = Some(Opened::new(key("nginx.service")));

    if log.is_some() {
        model.opened.as_mut().unwrap().want_log();
    }

    let watched = Watched {
        shown: Shown::default(),
        log: log.map(Ok),
    };

    let reply = model.watching.pretend((), Ok(watched));
    model.handle(UnitsMsg::Watched(reply));
}

fn entries(text: &str) -> Journal {
    Journal::Read(Entries {
        text: text.to_owned(),
        cut: Cut::Whole,
        cursor: None::<Cursor>,
    })
}

#[test]
fn failing_units_come_first_and_others_stay_behind_the_filter() {
    let mut model = loaded();
    assert_eq!(
        units(&model),
        ["loop.service", "backup.service", "nginx.service"]
    );

    model.with_all = true;
    model.refresh();
    assert_eq!(
        units(&model),
        [
            "loop.service",
            "backup.service",
            "dbus.service",
            "home.mount",
            "nginx.service"
        ]
    );
}

#[test]
fn a_new_failure_comes_before_an_old_one() {
    let mut model = loaded();
    model.handle(UnitsMsg::NewFailures(vec![key("nginx.service")]));
    model.refresh();

    assert_eq!(units(&model)[..2], ["nginx.service", "loop.service"]);
    assert_eq!(model.new_failures()[0]["key"], "system:nginx.service");
}

#[test]
fn a_search_reads_the_description_too() {
    let mut model = loaded();
    "about ng".clone_into(&mut model.query);
    model.refresh();

    assert_eq!(units(&model), ["nginx.service"]);
}

#[test]
fn another_host_shows_its_services_without_a_state() {
    let mut model = loaded();
    let reply = model.listing.pretend(
        (),
        Ok(Listing {
            here: false,
            units: Vec::new(),
            installed: None,
        }),
    );

    model.handle(UnitsMsg::Listed(reply));
    model.refresh();

    assert!(!model.here());
    assert_eq!(units(&model), ["backup.service", "nginx.service"]);
    assert_eq!(model.rows[0].active, "");
}

#[test]
fn a_look_at_the_state_keeps_the_units_that_never_ran() {
    let mut model = loaded();
    let mut again = listing();
    again.installed = None;

    let reply = model.listing.pretend((), Ok(again));
    model.handle(UnitsMsg::Listed(reply));
    model.refresh();

    assert!(units(&model).contains(&"backup.service"));
}

#[test]
fn a_followed_log_grows() {
    let mut model = loaded();
    open(&mut model, Some(entries("first")));

    for text in ["", "second"] {
        let reply = model.watching.pretend(
            (),
            Ok(Watched {
                shown: Shown::default(),
                log: Some(Ok(entries(text))),
            }),
        );

        model.handle(UnitsMsg::Watched(reply));
    }

    let log = model.opened.as_ref().unwrap().log_json();
    assert_eq!(log["text"], "first\nsecond");
    assert_eq!(log["state"], "ready");
}

#[test]
fn a_log_without_access_says_so() {
    let mut model = loaded();
    open(&mut model, Some(Journal::NoAccess));

    let log = model.opened.as_ref().unwrap().log_json();
    assert_eq!(log["state"], "no_access");
}

#[test]
fn another_target_closes_the_unit_and_keeps_what_failed() {
    let mut model = loaded();
    open(&mut model, None);
    model.handle(UnitsMsg::NewFailures(vec![key("nginx.service")]));
    model.handle(UnitsMsg::Reset);
    model.refresh();

    assert!(model.opened.is_none() && model.rows.is_empty());
    assert_eq!(model.new_failures().as_array().unwrap().len(), 1);
}

#[test]
fn a_failed_question_shows_its_error() {
    let mut model = loaded();
    let reply = model.listing.pretend((), Err(Unanswered::Crashed));
    model.handle(UnitsMsg::Listed(reply));

    assert_ne!(model.error(), "");
    assert!(!model.rows.is_empty(), "the last list stays");
}

#[test]
fn a_key_with_a_bad_name_is_refused() {
    assert_eq!(parse_key("system:--now.service"), None);
    assert_eq!(parse_key("root:a.service"), None);
    assert_eq!(key_text(&key("a.service")), "system:a.service");
}
