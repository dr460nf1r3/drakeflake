use super::*;

#[test]
fn locate_output_to_attributes() {
    assert_eq!(
        attributes("ripgrep.out\nripgrep-all.out\npython313Packages.foo.bin\nripgrep.out\n"),
        vec!["ripgrep", "ripgrep-all", "python313Packages.foo"]
    );
    let os = if cfg!(target_os = "macos") {
        "-darwin"
    } else {
        "-linux"
    };

    assert!(database_url().ends_with(os));
}

#[test]
fn other_suffixes_are_part_of_the_attribute() {
    assert_eq!(
        attributes("  \n  nodePackages.prettier \nqt6.qtbase.dev\nqt6.qtbase.out\n\n"),
        vec!["nodePackages.prettier", "qt6.qtbase"]
    );
    assert_eq!(attributes(""), Vec::<String>::new());
}

#[test]
fn only_program_names_are_looked_up() {
    let hub = Hub::default();

    for command in ["", "/usr/bin/rg", "../rg", "rg --help", "rg\n"] {
        assert_eq!(
            locate(hub.services(), &hub.nix(), command),
            Err(CommandLookupError::NotAProgramName),
            "{command:?}"
        );
    }
}

#[test]
fn packages_that_only_depend_on_the_program_are_left_out() {
    assert_eq!(attributes("ripgrep.out\n(vscode.out)\n"), ["ripgrep"]);
}

#[test]
fn a_download_that_ends_early_leaves_no_file() {
    use drakeflake_exec::ExecError;
    use drakeflake_exec::testing::{ScriptedRunner, failure, success};

    for (reply, files) in [
        (Err(ExecError::Cancelled(None)), 0),
        (Ok(failure("curl: (6) Could not resolve host")), 0),
        (Ok(success("\n200")), 1),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let partial = dir.path().join("files.part");
        let worked = reply.as_ref().is_ok_and(drakeflake_exec::Captured::success);

        let (_runner, exec) = ScriptedRunner::start(move |_| {
            std::fs::write(&partial, "data").unwrap();
            reply.clone()
        });

        assert_eq!(download_database(&exec, dir.path()).is_ok(), worked);
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), files);
    }
}
