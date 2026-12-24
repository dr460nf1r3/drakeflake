use core::str::FromStr as _;

use serde_json::json;

use super::*;

fn snapshot(values: &Value) -> ValueSnapshot {
    let entries: Map<String, Value> = values
        .as_object()
        .unwrap()
        .iter()
        .map(|(name, value)| (name.clone(), json!({ "u": ["/flake/a.nix"], "v": value })))
        .collect();

    ValueSnapshot::from_str(&Value::Object(entries).to_string()).unwrap()
}

fn compared(before: &Value, after: &Value) -> Vec<Difference> {
    differences(&snapshot(before), &snapshot(after))
}

fn line(at: &[&str], before: Option<Value>, after: Option<Value>) -> DifferentPart {
    DifferentPart {
        at: at.iter().map(|&key| key.to_owned()).collect(),
        before,
        after,
    }
}

#[test]
fn set_unset_and_changed_options_are_told_apart() {
    let found = compared(
        &json!({ "a": true, "b": 1_i32, "same": "x" }),
        &json!({ "b": 2_i32, "c": null, "same": "x" }),
    );

    assert_eq!(
        found,
        [
            Difference {
                name: "a".into(),
                kind: DifferenceKind::Unset,
                lines: vec![line(&[], Some(json!(true)), None)],
            },
            Difference {
                name: "b".into(),
                kind: DifferenceKind::Changed,
                lines: vec![line(&[], Some(json!(1_i32)), Some(json!(2_i32)))],
            },
            Difference {
                name: "c".into(),
                kind: DifferenceKind::Set,
                lines: vec![line(&[], None, Some(json!(null)))],
            },
        ]
    );
}

#[test]
fn only_the_items_a_list_lost_or_gained_are_named() {
    let package = |name: &str| json!({ "_drakeflakeDrv": name });

    let found = compared(
        &json!({ "p": [package("git-2"), package("vim-9"), package("vim-9")] }),
        &json!({ "p": [package("vim-9"), package("git-3")] }),
    );

    assert_eq!(
        found[0].lines,
        [
            line(&[], Some(package("git-2")), None),
            line(&[], Some(package("vim-9")), None),
            line(&[], None, Some(package("git-3"))),
        ]
    );
}

#[test]
fn a_new_order_shows_both_lists() {
    let found = compared(
        &json!({ "l": [1_i32, 2_i32] }),
        &json!({ "l": [2_i32, 1_i32] }),
    );

    assert_eq!(found[0].lines.len(), 1);
    assert_eq!(found[0].lines[0].after, Some(json!([2_i32, 1_i32])));
}

#[test]
fn nested_attributes_are_compared_one_by_one() {
    let found = compared(
        &json!({ "hosts": { "a": { "port": 80_i32, "tls": true }, "b": {} } }),
        &json!({ "hosts": { "a": { "port": 81_i32, "tls": true } } }),
    );

    assert_eq!(
        found[0].lines,
        [
            line(&["a", "port"], Some(json!(80_i32)), Some(json!(81_i32))),
            line(&["b"], Some(json!({})), None),
        ]
    );
}

#[test]
fn another_hash_of_a_store_path_is_no_difference() {
    let path = |hash: &str, end: &str| format!("x:/nix/store/{}-source/{end}", hash.repeat(32));

    assert_eq!(
        compared(
            &json!({ "p": path("a", "key.pub"), "l": [path("a", "k")] }),
            &json!({ "p": path("b", "key.pub"), "l": [path("b", "k")] }),
        ),
        []
    );
    assert_eq!(
        compared(
            &json!({ "p": path("a", "one") }),
            &json!({ "p": path("b", "two") })
        )
        .len(),
        1
    );
}
