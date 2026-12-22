use drakeflake_exec::testing::{ScriptedRunner, failure as failed, success};

use super::*;

fn answering(reply: drakeflake_exec::Captured) -> (std::sync::Arc<ScriptedRunner>, Nix) {
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(reply)]);

    (runner, Nix::new(exec))
}

#[test]
fn a_hive_reports_its_schema() {
    let (runner, nix) = answering(success("\"v0.5\"\n"));

    let hive = find_hive(&nix, "path:/flake").unwrap();

    assert_eq!(
        hive,
        Some(Hive {
            schema: Some("v0.5".to_owned())
        })
    );

    let calls = runner.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].program, "nix");
    assert!(calls[0].has_arg("path:/flake#colmenaHive"));
    assert_eq!(
        calls[0].arg_after("--apply"),
        Some("hive: hive.__schema or null")
    );
    assert_eq!(calls[0].cwd.as_deref(), Some(Path::new("/flake")));
}

#[test]
fn a_hive_without_schema_is_still_a_hive() {
    let (_, nix) = answering(success("null"));

    assert_eq!(
        find_hive(&nix, "path:/flake").unwrap(),
        Some(Hive { schema: None })
    );
}

#[test]
fn a_flake_without_the_output_is_no_hive() {
    let missing = "error: flake 'path:/flake' does not provide attribute \
        'packages.x86_64-linux.colmenaHive', 'legacyPackages.x86_64-linux.colmenaHive' or 'colmenaHive'";

    let (_, nix) = answering(failed(missing));

    assert_eq!(find_hive(&nix, "path:/flake").unwrap(), None);
}

#[test]
fn a_broken_hive_is_an_error() {
    let broken = "error: attribute 'nixpkgs' missing\n       at /flake/flake.nix:3:5";
    let (_, nix) = answering(failed(broken));

    find_hive(&nix, "path:/flake").unwrap_err();
}

#[test]
fn unexpected_output_is_an_error() {
    let (_, nix) = answering(success("{\"a\":1}"));

    find_hive(&nix, "path:/flake").unwrap_err();
}

#[test]
fn colmena_input_builds_through_get_flake() {
    let (runner, nix) = answering(success(
        "/nix/store/35f8f2nyfl2zqd74w0gdw5pf79a7h960-colmena-0.6.0\n",
    ));

    let program = colmena_from_input(&nix, Path::new("/flake")).unwrap();

    assert_eq!(
        program.as_deref(),
        Some(Path::new(
            "/nix/store/35f8f2nyfl2zqd74w0gdw5pf79a7h960-colmena-0.6.0/bin/colmena"
        ))
    );

    let calls = runner.calls();
    assert!(calls[0].has_arg("--impure") && calls[0].has_arg("--no-link"));
    assert_eq!(
        calls[0].arg_after("--expr"),
        Some(
            "(builtins.getFlake \"/flake\").inputs.colmena.packages.${builtins.currentSystem}.colmena"
        )
    );
    assert_eq!(calls[0].cwd.as_deref(), Some(Path::new("/flake")));
}

#[test]
fn nixos_anywhere_input_builds_its_own_package() {
    let (runner, nix) = answering(success(
        "/nix/store/35f8f2nyfl2zqd74w0gdw5pf79a7h960-nixos-anywhere-1.9.0\n",
    ));

    let program = nixos_anywhere_from_input(&nix, Path::new("/flake")).unwrap();

    assert_eq!(
        program.as_deref(),
        Some(Path::new(
            "/nix/store/35f8f2nyfl2zqd74w0gdw5pf79a7h960-nixos-anywhere-1.9.0/bin/nixos-anywhere"
        ))
    );
    assert_eq!(
        runner.calls()[0].arg_after("--expr"),
        Some(
            "(builtins.getFlake \"/flake\").inputs.nixos-anywhere.packages.${builtins.currentSystem}.nixos-anywhere"
        )
    );

    let (_, missing) = answering(failed("error: attribute 'nixos-anywhere' missing"));

    assert_eq!(
        nixos_anywhere_from_input(&missing, Path::new("/flake")).unwrap(),
        None
    );
}

#[test]
fn a_flake_without_colmena_input_has_none() {
    let (_, nix) = answering(failed("error: attribute 'colmena' missing"));

    assert_eq!(colmena_from_input(&nix, Path::new("/flake")).unwrap(), None);
}

#[test]
fn a_failed_colmena_build_is_an_error() {
    let (_, nix) = answering(failed("error: builder for '/nix/store/x.drv' failed"));

    colmena_from_input(&nix, Path::new("/flake")).unwrap_err();
}

#[test]
fn a_linked_flake_folder_is_resolved_for_get_flake() {
    let root = tempfile::tempdir().unwrap();
    let real = root.path().join("real");
    let link = root.path().join("link");
    std::fs::create_dir_all(&real).unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();

    let (runner, nix) = answering(failed("error: attribute 'colmena' missing"));
    colmena_from_input(&nix, &link).unwrap();

    let expected = format!(
        "(builtins.getFlake \"{}\")",
        real.canonicalize().unwrap().display()
    );

    assert!(
        runner.calls()[0]
            .arg_after("--expr")
            .unwrap()
            .starts_with(&expected)
    );
}

#[test]
fn a_flake_folder_with_quotes_stays_one_nix_string() {
    let (runner, nix) = answering(failed("error: attribute 'colmena' missing"));

    _ = colmena_from_input(&nix, Path::new("/tmp/a\"b${x}"));

    assert!(
        runner.calls()[0]
            .arg_after("--expr")
            .unwrap()
            .starts_with("(builtins.getFlake \"/tmp/a\\\"b\\${x}\")")
    );
}
