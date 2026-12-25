use std::fs;

use drakeflake_exec::Captured;
use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::*;

/// Writes `files` below `system`, with `@` for the folder of the system itself.
pub fn write(system: &Path, files: &[(&str, &str)]) {
    for (name, text) in files {
        let file = system.join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text.replace('@', system.to_str().unwrap())).unwrap();
    }
}

fn store(name: &str) -> StorePath {
    format!("/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-{name}")
        .parse()
        .unwrap()
}

#[test]
fn packages_and_sizes_come_from_both_closures() {
    let (_runner, exec) = ScriptedRunner::start(|call| {
        let path = |name| store(name).to_string();

        Ok(if call.has_arg(path("old")) {
            success(&format!("{} 10\n{} 90\n", path("old"), path("git-2.1")))
        } else {
            success(&format!("{} 10\n{} 95\n", path("new"), path("git-2.2")))
        })
    });

    let systems = Systems {
        running: &store("old"),
        built: &store("new"),
        run: Path::new("/"),
    };

    let impact = Impact::of(&exec, systems, None).unwrap();

    assert!(!impact.same);
    assert_eq!((impact.old_size, impact.new_size), (100, 105));
    assert_eq!(impact.packages.len(), 1);
    assert_eq!(impact.packages[0].new, ["2.2"]);
}

#[test]
fn the_running_system_has_no_changes_and_an_unread_one_no_result() {
    let system = store("same");
    let systems = Systems {
        running: &system,
        built: &system,
        run: Path::new("/"),
    };

    let compare = |answer: fn(&str) -> Captured| {
        let (_runner, exec) = ScriptedRunner::start(move |_| Ok(answer("")));
        Impact::of(&exec, systems, None)
    };

    assert!(compare(success).unwrap().same);
    assert_eq!(compare(failure), None);
}

#[test]
fn a_display_manager_that_goes_down_ends_the_session() {
    let mut impact = Impact::default();
    impact.units.kept = vec!["display-manager.service".parse().unwrap()];
    assert_eq!(impact.session_units().count(), 0);

    impact.units.restart = vec![
        "nginx.service".parse().unwrap(),
        "greetd.service".parse().unwrap(),
    ];
    assert_eq!(
        impact.session_units().collect::<Vec<_>>(),
        ["greetd.service"]
    );
}

#[test]
fn a_store_file_is_found_behind_the_marks_of_systemd() {
    for start in ["@", "+@", ""] {
        let unit = format!("ExecStart=\nExecStart={start}/nix/store/x-start/bin/start start\n");

        assert_eq!(
            store_file(&unit, "-start/bin/start"),
            Some(Path::new("/nix/store/x-start/bin/start"))
        );
    }

    assert_eq!(store_file("ExecStart=/bin/true", "-start/bin/start"), None);
}
