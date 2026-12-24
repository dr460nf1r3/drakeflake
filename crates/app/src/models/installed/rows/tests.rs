use core::time::Duration;

use drakeflake_closure::StoreName;
use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;

const ANSWER: &str = r#"{
  "/nix/store/a-nixos-system-alpha": {"narSize": 1, "references": ["/nix/store/b-system-path"]},
  "/nix/store/b-system-path": {"narSize": 2, "references": ["/nix/store/c-Zoo-1.0", "/nix/store/d-app-1.0"]},
  "/nix/store/c-Zoo-1.0": {"narSize": 50, "references": []},
  "/nix/store/d-app-1.0": {"narSize": 8, "references": ["/nix/store/e-data-1"]},
  "/nix/store/e-data-1": {"narSize": 45, "references": []}
}"#;

fn closure() -> Closure {
    let (_, exec) = ScriptedRunner::answering(vec![Ok(success(ANSWER))]);

    drakeflake_closure::read(&exec, &["/nix/store/a-nixos-system-alpha".into()], None).unwrap()
}

fn names(answer: &Value) -> Vec<&str> {
    answer["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["name"].as_str().unwrap())
        .collect()
}

#[test]
fn each_order_puts_other_rows_first() {
    let closure = closure();

    assert_eq!(
        names(&search(&closure, "-1", "freed", false)),
        ["app", "Zoo", "data"]
    );
    assert_eq!(
        names(&search(&closure, "-1", "size", false)),
        ["Zoo", "data", "app"]
    );
    assert_eq!(
        names(&search(&closure, "-1", "name", false)),
        ["app", "data", "Zoo"]
    );
}

#[test]
fn every_word_of_a_search_must_match() {
    let closure = closure();

    assert_eq!(search(&closure, "ZOO 1.0", "size", false)["matches"], 1_i32);
    assert_eq!(search(&closure, "zoo 2.0", "size", false)["matches"], 0_i32);
    assert_eq!(search(&closure, "", "size", true)["matches"], 0_i32);
}

#[test]
fn a_reason_links_to_the_option() {
    let reasons = reasons(&closure(), "/nix/store/e-data-1");

    assert_eq!(reasons["chains"][0]["origin"], "system-packages");
    assert_eq!(reasons["chains"][0]["option"], "environment.systemPackages");
    assert_eq!(
        reasons["chains"][0]["chain"],
        json!(["nixos-system-alpha", "system-path", "app-1.0", "data-1"])
    );
}

#[test]
fn a_build_names_its_time_its_option_and_a_certain_cause() {
    let build = |name: &str, took| Build {
        path: "/nix/store/d-app-1.0".to_owned(),
        deriver: format!("/nix/store/{name}.drv"),
        name: StoreName::of(name),
        took,
        has_log: true,
        reasons: closure().reasons("/nix/store/d-app-1.0", 1),
    };

    let found = Builds {
        long: vec![
            build("d-app-1.0", Some(Duration::from_secs(90))),
            build("e-data-1", None),
        ],
        short: 3,
        short_total: Duration::from_secs(4),
        untimed: 0,
    };

    let causes = BTreeMap::from([("/nix/store/d-app-1.0.drv".to_owned(), BuildCause::Unfree)]);
    let answer = builds(&found, &causes);

    assert_eq!(answer["seconds"], 94_i32);
    assert_eq!(answer["rows"][0]["seconds"], 90_i32);
    assert_eq!(answer["rows"][0]["cause"], "unfree");
    assert_eq!(
        answer["rows"][0]["reason"]["option"],
        "environment.systemPackages"
    );
    assert_eq!(answer["rows"][1]["seconds"], Value::Null);
    assert_eq!(answer["rows"][1]["cause"], "");
}
