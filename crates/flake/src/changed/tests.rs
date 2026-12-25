use std::path::PathBuf;

use drakeflake_exec::Captured;
use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};

use super::*;
use crate::flake_target::SystemKind;

const BEFORE: &str = "{ a = 1; } # end";
const AFTER: &str = "{ }";

struct Fixture {
    dir: TempDir,
}

impl Fixture {
    /// The store copy of the flake, which is also its folder.
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("hosts")).unwrap();
        std::fs::write(dir.path().join("hosts/own.nix"), BEFORE).unwrap();
        std::os::unix::fs::symlink("hosts/own.nix", dir.path().join("link.nix")).unwrap();
        Self { dir }
    }

    fn changed(&self, nix: &Nix, before: &str) -> Result<ChangedFlake, FlakeError> {
        let target = Target {
            flake: self.dir.path().to_string_lossy().into_owned(),
            host: "alpha".into(),
            kind: SystemKind::NixOs,
        };

        let change = ChangedText {
            file: "hosts/own.nix".to_owned(),
            before: before.to_owned(),
            after: AFTER.to_owned(),
        };

        ChangedFlake::new(nix, &target, self.dir.path(), &[change])
    }

    fn prefetched(&self) -> Captured {
        success(&format!(
            r#"{{"storePath":"{}"}}"#,
            self.dir.path().display()
        ))
    }

    /// `answer` gets whether the changed version is asked for.
    fn effect(&self, answer: impl Fn(bool) -> Captured + Send + Sync + 'static) -> Effect {
        let source = self.prefetched();
        let (_, exec) = ScriptedRunner::start(move |call| {
            Ok(if call.has_arg("prefetch") {
                source.clone()
            } else {
                answer(call.has_arg("drakeflake-changed=/"))
            })
        });

        let nix = Nix::new(exec);
        let host = Host {
            name: "alpha".into(),
            kind: SystemKind::NixOs,
        };

        self.changed(&nix, BEFORE)
            .unwrap()
            .effects(&nix, &[host], &["a".into()])
            .remove(0)
            .unwrap()
    }
}

fn answer(system: &str, stderr: &str) -> Captured {
    Captured::new(
        Some(0),
        format!(r#"{{"values":{{"a":1}},"system":"{system}"}}"#).into_bytes(),
        stderr.to_owned(),
    )
}

fn expression(call: &Call) -> String {
    std::fs::read_to_string(call.arg_after("--file").unwrap()).unwrap()
}

#[test]
fn the_copy_holds_both_texts_in_the_place_of_the_file() {
    let fixture = Fixture::new();
    let (_, exec) = ScriptedRunner::answering(vec![Ok(fixture.prefetched())]);
    let flake = fixture.changed(&Nix::new(exec), BEFORE).unwrap();
    let copy = flake.folder.path().join(COPY);
    let text = std::fs::read_to_string(copy.join("hosts/own.nix")).unwrap();

    assert!(text.contains(&format!("then (\n{AFTER}\n) else (\n{BEFORE}\n)")));
    assert_eq!(
        std::fs::read_link(copy.join("link.nix")).unwrap(),
        PathBuf::from("hosts/own.nix")
    );
    assert_eq!(
        std::fs::read_to_string(fixture.dir.path().join("hosts/own.nix")).unwrap(),
        BEFORE
    );
}

#[test]
fn a_file_that_nix_reads_differently_is_refused() {
    let fixture = Fixture::new();
    let (_, exec) = ScriptedRunner::answering(vec![Ok(fixture.prefetched())]);

    assert!(matches!(
        fixture.changed(&Nix::new(exec), "{ a = 2; }"),
        Err(FlakeError::NotInSource(file)) if file == "hosts/own.nix"
    ));
}

#[test]
fn only_the_same_system_counts_as_no_effect() {
    let fixture = Fixture::new();
    let read = "warning: x\ntrace: drakeflake reads hosts/own.nix\n";

    assert_eq!(
        fixture.effect(move |_| answer("one", read)),
        Effect::None {
            read: BTreeSet::from(["hosts/own.nix".to_owned()])
        }
    );
    assert_eq!(
        fixture.effect(move |changed| answer(if changed { "two" } else { "one" }, read)),
        Effect::Changes
    );
    assert!(matches!(
        fixture.effect(move |changed| if changed {
            failure("error: no")
        } else {
            answer("one", read)
        }),
        Effect::Breaks(error) if error.contains("no")
    ));

    // It does not read the file, so there is nothing to compare.
    assert_eq!(
        fixture.effect(|changed| answer(if changed { "two" } else { "one" }, "")),
        Effect::None {
            read: BTreeSet::new()
        }
    );
}

#[test]
fn a_home_has_another_system_and_names_stay_text() {
    let fixture = Fixture::new();
    let source = fixture.prefetched();
    let (_, exec) = ScriptedRunner::start(move |call| {
        if call.has_arg("prefetch") {
            return Ok(source.clone());
        }

        let text = expression(call);
        assert!(
            text.contains("self.homeConfigurations.\"alice@\\${x}\""),
            "{text}"
        );
        assert!(text.contains("sys.activationPackage.drvPath"), "{text}");
        Ok(answer("one", ""))
    });

    let nix = Nix::new(exec);
    let host = Host {
        name: "alice@${x}".into(),
        kind: SystemKind::Home,
    };

    let flake = fixture.changed(&nix, BEFORE).unwrap();
    flake
        .effects(&nix, &[host], &["a".into()])
        .remove(0)
        .unwrap();
}
