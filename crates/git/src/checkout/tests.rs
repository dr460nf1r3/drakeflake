use std::path::Path;

use drakeflake_exec::Captured;
use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::*;

fn read(place: Captured, status: &str) -> Result<Checkout, RepositoryError> {
    let (_runner, exec) = ScriptedRunner::answering(vec![Ok(place), Ok(success(status))]);

    Repository::at(&exec, Path::new("/flake")).checkout()
}

fn head(status: &str) -> Head {
    read(success("true\n\n.git/FETCH_HEAD\n"), status)
        .unwrap()
        .head
}

fn branch(upstream: Option<(&str, Option<Distance>)>) -> Head {
    Head::Branch {
        name: "main".to_owned(),
        upstream: upstream.map(|(name, distance)| Upstream {
            name: name.to_owned(),
            distance,
        }),
    }
}

#[test]
fn the_status_tells_how_far_the_branch_is_from_its_upstream() {
    let distance = Distance {
        ahead: 1,
        behind: 12,
    };

    let found = read(
        success("true\nhosts/my flake/\n.git/FETCH_HEAD\n"),
        "# branch.oid 1234\n# branch.head main\n# branch.upstream origin/main\n# branch.ab +1 -12\n1 .M N... 100644 100644 100644 a a flake.nix\n? notes\n",
    )
    .unwrap();

    assert_eq!(found.head, branch(Some(("origin/main", Some(distance)))));
    assert_eq!(found.changed, 2);
    assert_eq!(found.folder, "hosts/my flake");
    assert_eq!(found.fetched, None);
}

#[test]
fn a_branch_without_a_fetched_upstream_has_no_distance() {
    assert_eq!(head("# branch.head (detached)\n"), Head::Detached);
    assert_eq!(head("# branch.head main\n"), branch(None));
    assert_eq!(
        head("# branch.head main\n# branch.upstream origin/main\n"),
        branch(Some(("origin/main", None)))
    );
}

#[test]
fn a_folder_that_cannot_be_read_says_why() {
    let refused = failure("fatal: detected dubious ownership in repository at '/flake'");
    let outside = failure("fatal: not a git repository (or any of the parent directories): .git");
    let broken = failure("fatal: bad config line 1 in file .git/config");

    assert!(matches!(
        read(refused, ""),
        Err(RepositoryError::Refused(_))
    ));
    assert!(matches!(
        read(outside, ""),
        Err(RepositoryError::NoRepository)
    ));
    assert!(matches!(
        read(success("false\n\nFETCH_HEAD\n"), ""),
        Err(RepositoryError::NoRepository)
    ));

    let error = read(broken, "").unwrap_err().to_string();
    assert!(error.ends_with("bad config line 1 in file .git/config"));
}

#[test]
fn an_empty_fetch_file_is_a_failed_fetch() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("FETCH_HEAD");

    assert_eq!(last_fetch(&file), None);
    std::fs::write(&file, "").unwrap();
    assert_eq!(last_fetch(&file), None);
    std::fs::write(&file, "1234").unwrap();
    assert!(last_fetch(&file).is_some());
}
