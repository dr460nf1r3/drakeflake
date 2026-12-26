use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;
use crate::read::read;

/// `app` reaches `lib` over `left` and over `right`. The system needs `tool` as well, which only keeps `data`.
const ANSWER: &str = r#"{
  "/s/a-nixos-system-alpha": {"narSize": 1, "references": ["/s/b-system-path", "/s/h-tool-1.0"]},
  "/s/b-system-path": {"narSize": 2, "references": ["/s/c-app-1.0"]},
  "/s/c-app-1.0": {"narSize": 4, "references": ["/s/d-left-1.0", "/s/e-right-1.0", "/s/c-app-1.0"]},
  "/s/d-left-1.0": {"narSize": 8, "references": ["/s/f-lib-2.0"]},
  "/s/e-right-1.0": {"narSize": 16, "references": ["/s/f-lib-2.0"]},
  "/s/f-lib-2.0": {"narSize": 32, "references": []},
  "/s/g-data-1.0-man": {"narSize": 64, "references": []},
  "/s/h-tool-1.0": {"narSize": 1, "references": ["/s/g-data-1.0-man", "/s/i-data-1.0"]},
  "/s/i-data-1.0": {"narSize": 1, "references": []}
}"#;
const APP: &str = "/s/c-app-1.0";
const LIB: &str = "/s/f-lib-2.0";
const TOOL: &str = "/s/h-tool-1.0";

fn closure() -> Closure {
    let (_, exec) = ScriptedRunner::answering(vec![Ok(success(ANSWER))]);

    read(&exec, &["/s/a-nixos-system-alpha".into()], None).unwrap()
}

fn names(packages: Vec<&Package>) -> Vec<&str> {
    packages
        .into_iter()
        .map(|package| package.name.name.as_str())
        .collect()
}

#[test]
fn both_directions_start_with_what_frees_the_most() {
    let closure = closure();

    assert_eq!(names(closure.next(LIB, Way::Users)), ["right", "left"]);
    assert_eq!(names(closure.next(APP, Way::Needs)), ["right", "left"]);
    assert_eq!(names(closure.next(APP, Way::Users)), ["system-path"]);
    assert_eq!(names(closure.next("/s/z-gone", Way::Needs)), [""; 0]);
}

#[test]
fn what_two_parts_share_is_kept_by_the_package_above_them() {
    let closure = closure();
    let kept = closure.next(APP, Way::Kept);

    let below: u64 = kept.iter().map(|package| package.freed).sum();
    let app = closure.package(APP).unwrap();
    assert_eq!(names(kept), ["lib", "right", "left"]);
    assert_eq!(app.size + below, app.freed);
    assert_eq!(names(closure.next("/s/d-left-1.0", Way::Kept)), [""; 0]);
}

#[test]
fn all_ways_between_two_packages_are_found() {
    let closure = closure();
    let diamond = HashSet::from([APP, "/s/d-left-1.0", "/s/e-right-1.0", LIB]);

    assert_eq!(closure.between(APP, LIB, Way::Needs), diamond);
    assert_eq!(closure.between(LIB, APP, Way::Users), diamond);
    assert_eq!(
        closure.between(APP, LIB, Way::Kept),
        HashSet::from([APP, LIB])
    );
    assert!(closure.between(APP, TOOL, Way::Needs).is_empty());
}

#[test]
fn a_route_has_both_ends_and_no_detour() {
    let closure = closure();
    let route = closure.shortest(LIB, "/s/a-nixos-system-alpha", Way::Users);

    assert_eq!(route.len(), 5);
    assert_eq!(
        (route.first(), route.last()),
        (Some(&LIB), Some(&"/s/a-nixos-system-alpha"))
    );
    assert_eq!(closure.shortest(APP, APP, Way::Needs), [APP]);
    assert_eq!(closure.shortest(APP, TOOL, Way::Users), [""; 0]);
}

#[test]
fn a_package_never_comes_after_itself() {
    let closure = closure();

    for way in [Way::Users, Way::Needs, Way::Kept] {
        assert!(closure.reached(APP, way).all(|package| package.path != APP));
    }

    assert_eq!(closure.reached(APP, Way::Needs).count(), 3);
}

#[test]
fn a_package_names_its_origin_and_the_list_that_holds_it() {
    let closure = closure();

    let path = closure.node("/s/b-system-path").unwrap();
    assert_eq!(path.origin, Some(Origin::SystemPackages));
    assert!(!path.listed);

    let app = closure.node(APP).unwrap();
    assert_eq!(app.origin, None);
    assert!(app.listed);
    assert!(!closure.node(TOOL).unwrap().listed);
}

#[test]
fn a_name_finds_the_main_output() {
    let closure = closure();
    let found = |name, release| closure.find(name, release).map(|found| found.path.as_str());

    assert_eq!(found("data", ""), Some("/s/i-data-1.0"));
    assert_eq!(found("lib", "2.0"), Some(LIB));
    assert_eq!(found("lib", "3.0"), None);
}
