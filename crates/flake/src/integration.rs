use drakeflake_render::HostName;

use crate::{Nix, SystemKind, Target};

#[must_use = "the context is only built"]
fn nix() -> Nix {
    Nix::system()
}

#[cfg(test)]
mod tests;

/// An ignored test run without its fixture must fail, not pass without testing anything.
fn required(variable: &str) -> String {
    std::env::var(variable).unwrap_or_else(|_| panic!("set {variable}"))
}

#[must_use = "the target is only read, nothing runs yet"]
pub fn target() -> Target {
    Target {
        flake: required("DRAKEFLAKE_TEST_FLAKE"),
        host: HostName::from(required("DRAKEFLAKE_TEST_HOST")),
        kind: SystemKind::NixOs,
    }
}

fn copied_target() -> (Target, tempfile::TempDir) {
    let source = required("DRAKEFLAKE_TEST_FLAKE");
    let host = required("DRAKEFLAKE_TEST_HOST");
    let parent = tempfile::TempDir::new().expect("temp dir for the fixture copy");
    let dir = parent.path().join("flake");

    let copy = std::process::Command::new("cp")
        .args(["-r", &source, &dir.to_string_lossy()])
        .status()
        .expect("cp -r the fixture");

    assert!(copy.success(), "cp -r {source} failed");

    let writable = std::process::Command::new("chmod")
        .args(["-R", "u+w", &dir.to_string_lossy()])
        .status()
        .expect("chmod the fixture copy");

    assert!(writable.success(), "chmod the fixture copy failed");

    (
        Target {
            flake: dir.to_string_lossy().into_owned(),
            host: host.into(),
            kind: SystemKind::NixOs,
        },
        parent,
    )
}
