use drakeflake_flake::PackageUser;
use drakeflake_state::ManagedState;

use super::*;
use crate::hub::package_policy::{ByHand, Cause, Kind, Problem};
use crate::models::recorded;

/// What `package-meta.nix` of the flake crate asks for.
fn meta() -> serde_json::Value {
    json!({
        "name": "git-2.51.0",
        "version": "2.51.0",
        "description": "Version control",
        "longDescription": "Keeps every version.",
        "homepage": "https://git-scm.com/",
        "licenses": ["GPL-2.0-only"],
        "unfree": false,
        "mainProgram": "git",
        "maintainers": ["alice"],
        "position": "pkgs/by-name/gi/git/package.nix:1",
        "nixpkgsRev": "0123456789abcdef0123456789abcdef01234567",
        "broken": false,
        "outputs": ["out", "man"],
    })
}

fn problem() -> Problem {
    Problem {
        attr: "git".into(),
        kind: Kind::Insecure,
        name: "git-2.51.0".to_owned(),
        also: vec!["steam".to_owned()],
        vulnerabilities: vec!["CVE-2026-0001".to_owned()],
        mergeable: true,
        every: true,
        by_hand: Some(ByHand {
            cause: Cause::Defined,
            files: vec!["own.nix".to_owned()],
            line: "nixpkgs.config.permittedInsecurePackages = [ \"git-2.51.0\" ];".to_owned(),
        }),
    }
}

#[test]
fn the_model_is_recorded() {
    let mut model = with_index();
    let mut plan = ManagedState::default();
    plan.packages.insert("git".into());
    model.hub.set_staged_plan(plan);

    model.handle(PackagesMsg::Users(vec![PackageUser {
        name: "alice".into(),
        home: true,
        packages: vec!["git".to_owned()],
    }]));
    model.handle(PackagesMsg::Sets(vec!["python3Packages".to_owned()]));
    model.handle(PackagesMsg::Problems(
        Vec::new(),
        vec![
            problem(),
            Problem {
                by_hand: None,
                ..problem()
            },
        ],
    ));
    model.handle(PackagesMsg::Details {
        attr: "git".into(),
        result: Ok(meta()),
    });

    model.overview_command = "rg".to_owned();
    model.overview_commands = vec!["ripgrep".into()];

    recorded::check(
        "packages",
        &[
            ("users", model.users()),
            ("overview_commands", model.overview_commands()),
            ("top", model.top("git".to_owned(), 5)),
            ("details", model.details("git".to_owned())),
            ("details", model.details("gone".to_owned())),
            ("problems", model.problems(String::new())),
            ("package_sets", model.package_sets()),
        ],
    );
}
