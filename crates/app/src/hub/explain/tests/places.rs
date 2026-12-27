use drakeflake_explain::Place;

use super::super::places::{definitions, lines_with, location};
use super::*;

fn at(file: &str, line: usize) -> Place {
    Place {
        file: file.to_owned(),
        line,
    }
}

#[test]
fn a_copy_in_the_store_becomes_the_file_of_the_flake() {
    let dir = tempfile::tempdir().unwrap();
    let own = dir.path().join("own.nix");
    fs::write(&own, "{ }").unwrap();

    let plain = own.to_string_lossy().into_owned();
    let git = format!("«git+file://{}?dirty=1»/own.nix", dir.path().display());

    for file in [
        "/nix/store/a-source/own.nix",
        "«path:/nix/store/a-source?narHash=sha256-x%3D»/own.nix",
        &plain,
        &git,
    ] {
        let found = location(&at(file, 3), Some(dir.path())).unwrap();
        assert_eq!(
            (found.file.as_path(), found.line),
            (own.as_path(), 3),
            "{file}"
        );
        assert!(found.local);
    }
}

#[test]
fn a_file_outside_the_flake_is_named_only() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("own.nix"), "{ }").unwrap();
    let outside = format!("{}/x/../../other.nix", dir.path().display());

    for file in ["/nix/store/a-source/gone.nix", "/etc/passwd", &outside] {
        let found = location(&at(file, 1), Some(dir.path())).unwrap();
        assert!(!found.local, "{file}");
        assert_eq!(found.display, file);
    }

    for nowhere in [
        "«string»",
        "«nix-internal»/derivation-internal.nix",
        "own.nix",
    ] {
        assert_eq!(location(&at(nowhere, 1), Some(dir.path())), None);
    }
}

#[test]
fn a_definition_has_the_line_of_the_option() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("own.nix"),
        "{\n  networking.hostName = \"a\";\n}\n",
    )
    .unwrap();

    let elsewhere = tempfile::tempdir().unwrap();
    let module = elsewhere.path().join("module.nix");
    fs::write(
        &module,
        "{\n  config = {\n    networking.hostName = \"b\";\n  };\n}\n",
    )
    .unwrap();

    let files = vec![
        "/nix/store/a-source/own.nix".to_owned(),
        module.to_string_lossy().into_owned(),
        "/nix/store/gone/other.nix".to_owned(),
    ];

    let found = definitions("networking.hostName", files, Some(dir.path()));
    let lines: Vec<usize> = found.iter().map(|place| place.line).collect();

    assert_eq!(lines, [2, 3, 0], "a file that is gone has no line");
}

#[test]
fn an_old_hash_is_found_in_the_files_of_the_flake() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("own.nix"),
        "{\n  hash = \"sha256-old=\";\n}\n",
    )
    .unwrap();

    let hub = Hub::default();
    let nix = hub.nix();
    let around = Surroundings::new(hub.session(), nix.context(), Some(dir.path().to_path_buf()));

    let found = lines_with("sha256-old=", &around);
    assert_eq!((&*found[0].display, found[0].line), ("own.nix", 2));
    assert_eq!(lines_with("sha256-other=", &around), []);
}
