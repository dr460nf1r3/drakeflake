use std::os::unix::fs::PermissionsExt as _;
use std::sync::Mutex;

use drakeflake_edit::ImportedBy;
use drakeflake_exec::Captured;
use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};

use super::*;
use crate::hub::test_support::{console_lines, local_target, set_target};

const OWN: &str = "{\n  a = 1;\n  b = 2;\n  c = 3;\n}\n";

/// Which systems differ when one of these settings is gone, as `host option`.
type Needed = &'static [&'static str];

struct Fixture {
    dir: tempfile::TempDir,
    hub: Arc<Hub>,
}

impl Fixture {
    /// The host `box` imports `own.nix`. `nodes` are those of the hive.
    fn new(nodes: &'static str, needed: Needed) -> Self {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("own.nix"), OWN).unwrap();
        std::fs::write(dir.path().join("flake.nix"), "{ }\n").unwrap();

        let source = dir.path().to_string_lossy().into_owned();
        let (_, exec) =
            ScriptedRunner::start(move |call| Ok(reply(call, (&source, nodes), needed)));

        let hub = Arc::new(Hub::with_context(exec));
        set_target(&hub, Some(local_target(dir.path())));

        Self { dir, hub }
    }

    fn proven(&self, options: &[&str]) -> (Result<Vec<String>, String>, Vec<String>) {
        let mut notes = Vec::new();

        let fixes = options
            .iter()
            .map(|name| {
                let fix = Fix::RemoveSetting {
                    option: (*name).into(),
                    imported_by: ImportedBy::System,
                };

                ("own.nix".to_owned(), fix)
            })
            .collect();

        let kept = proven(
            &self.hub,
            &self.hub.nix(),
            (&local_target(self.dir.path()), self.dir.path()),
            fixes,
            &mut notes,
        );

        let names = kept
            .map(|rest| {
                rest.fixes
                    .into_iter()
                    .filter_map(|(file, fix)| Removal::of(file, fix))
                    .map(|removal| removal.option.to_string())
                    .collect()
            })
            .map_err(|error| error.to_string());

        (names, notes)
    }
}

fn reply(call: &Call, (source, nodes): (&str, &str), needed: Needed) -> Captured {
    let apply = call.arg_after("--apply").unwrap_or_default();

    if call.has_arg("prefetch") {
        return success(&format!(r#"{{"storePath":"{source}"}}"#));
    }

    if apply == "builtins.attrNames" {
        let asks = |output: &str| {
            call.args
                .iter()
                .any(|arg| arg.to_string_lossy().ends_with(output))
        };

        return success(if asks("#nixosConfigurations") {
            r#"["box","beta","gamma"]"#
        } else if asks(".nodes") {
            nodes
        } else {
            "[]"
        });
    }

    call.arg_after("--file").map_or_else(
        || failure("no"),
        |file| system(call, Path::new(file), needed),
    )
}

fn system(call: &Call, file: &Path, needed: Needed) -> Captured {
    let expression = std::fs::read_to_string(file).unwrap();
    let copy = std::fs::read_to_string(file.parent().unwrap().join("source/own.nix")).unwrap();
    let (changed, _) = copy.split_once("\n) else (").unwrap();

    let host = ["box", "beta", "gamma"]
        .into_iter()
        .find(|host| expression.contains(&format!("nixosConfigurations.\"{host}\"")))
        .unwrap();

    let differs = call.has_arg("drakeflake-changed=/")
        && needed.iter().any(|entry| {
            let (needs, option) = entry.split_once(' ').unwrap();
            needs == host && !changed.contains(&format!("{option} = "))
        });

    if needed.contains(&"broken beta") && host == "beta" {
        return failure("error: beta is broken");
    }

    Captured::new(
        Some(0),
        format!(r#"{{"values":{{}},"system":"{differs}"}}"#).into_bytes(),
        "trace: drakeflake reads own.nix\n".to_owned(),
    )
}

#[test]
fn a_setting_that_another_host_needs_stays_and_the_others_go() {
    let fixture = Fixture::new("[]", &["beta b"]);
    let (kept, notes) = fixture.proven(&["a", "b", "c"]);

    assert_eq!(kept.unwrap(), ["a", "c"]);
    assert_eq!(notes, ["b in own.nix stays. beta would change without it."]);
    assert_eq!(console_lines(&fixture.hub), notes);
}

#[test]
fn a_host_that_does_not_name_the_file_counts_too() {
    let (refused, _) = Fixture::new("[]", &["gamma a"]).proven(&["a"]);
    assert_eq!(
        refused.unwrap_err(),
        "a in own.nix stays. gamma would change without it."
    );
}

#[test]
fn nodes_of_the_hive_have_to_be_hosts() {
    let (kept, notes) = Fixture::new(r#"["box"]"#, &[]).proven(&["a"]);
    assert_eq!(kept.unwrap(), ["a"]);
    assert_eq!(notes, [HIVE_NOTE]);

    let (refused, _) = Fixture::new(r#"["box","delta"]"#, &[]).proven(&["a"]);
    let refused = refused.unwrap_err();
    assert!(refused.ends_with("cannot be compared: delta"), "{refused}");
}

#[test]
fn a_host_that_cannot_be_evaluated_keeps_every_setting() {
    let (kept, notes) = Fixture::new("[]", &["broken beta"]).proven(&["a", "b"]);

    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        kept.unwrap_err()
            .starts_with("No setting is removed. beta can use the file too"),
        "{notes:?}"
    );
}

#[test]
fn other_fixes_need_no_proof() {
    let fixture = Fixture::new("[]", &[]);
    let mut notes = Vec::new();

    let kept = proven(
        &fixture.hub,
        &fixture.hub.nix(),
        (&local_target(fixture.dir.path()), fixture.dir.path()),
        vec![("gone.nix".to_owned(), Fix::DeadCode)],
        &mut notes,
    );

    assert_eq!(kept.unwrap().fixes.len(), 1);
    assert_eq!(notes, Vec::<String>::new());
}

/// `b` wins over a `lib.mkDefault`, and nothing evaluates without `c`.
#[test]
fn only_settings_with_the_same_value_afterwards_are_found() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("own.nix"), OWN).unwrap();
    std::fs::write(dir.path().join("flake.nix"), "{ }\n").unwrap();

    let root = dir.path().to_string_lossy().into_owned();
    let tries = Arc::new(Mutex::new(0_usize));
    let counted = Arc::clone(&tries);

    let (_, exec) = ScriptedRunner::start(move |call| {
        let apply = call.arg_after("--apply").unwrap_or_default();

        Ok(if call.has_arg("prefetch") {
            success(&format!(r#"{{"storePath":"{root}"}}"#))
        } else if apply.contains("definitionsWithLocations") {
            let row = |name: &str| {
                format!(
                    r#""{name}":{{"user":null,"loc":["{name}"],"value":"same","definitions":[{{"file":"/nix/store/x-source/own.nix","without":"same"}}]}}"#
                )
            };

            success(&format!("{{{},{},{}}}", row("a"), row("b"), row("c")))
        } else if let Some(file) = call.arg_after("--file") {
            *counted.lock().unwrap() += 1;
            let copy = Path::new(file).with_file_name("source").join("own.nix");
            let copy = std::fs::read_to_string(copy).unwrap();
            let (changed, _) = copy.split_once("\n) else (").unwrap();

            if changed.contains("c = 3") {
                success(r#"{"values":{"a":"same","b":"other"},"system":null}"#)
            } else {
                failure("error: infinite recursion")
            }
        } else if apply.contains("valueAt") {
            success(r#"{"a":"same","b":"same","c":"same"}"#)
        } else {
            failure("no")
        })
    });

    let nix = Nix::new(exec);
    let findings = found(&nix, &local_target(dir.path()), dir.path()).unwrap();
    let names: Vec<_> = findings
        .iter()
        .map(|finding| finding.text.as_str())
        .collect();

    assert_eq!(names, ["a"]);

    // All three, `a`, then `b` with `c`, `b`, `c`.
    assert_eq!(*tries.lock().unwrap(), 5);

    let read_only = std::fs::Permissions::from_mode(0o444);
    std::fs::set_permissions(dir.path().join("own.nix"), read_only).unwrap();
    let locked = found(&nix, &local_target(dir.path()), dir.path()).unwrap();

    assert_eq!(locked[0].fix, None);
    assert!(
        matches!(&locked[0].kind, Kind::Useless(useless) if useless.refusal.as_deref() == Some("You are not allowed to write own.nix."))
    );
}

#[test]
fn a_file_edited_during_the_check_is_not_changed() {
    let texts = BTreeMap::from([("own.nix".to_owned(), OWN.to_owned())]);

    let change = |before: &str| FileChange {
        file: "own.nix".to_owned(),
        before: before.to_owned(),
        after: String::new(),
        diff: String::new(),
    };

    check_unedited(&texts, &[change(OWN)]).unwrap();
    check_unedited(&texts, &[change("{ a = 99; }")]).unwrap_err();
}

#[test]
fn one_fix_without_an_option_reads_every_value_again() {
    let removal = (
        "a.nix".to_owned(),
        Fix::RemoveSetting {
            option: "a.b".into(),
            imported_by: ImportedBy::System,
        },
    );

    let dead = ("a.nix".to_owned(), Fix::DeadCode);

    assert_eq!(
        affects(core::slice::from_ref(&removal)),
        Affects::Options(vec!["a.b".into()])
    );
    assert_eq!(affects(&[removal, dead]), Affects::Anything);
}
