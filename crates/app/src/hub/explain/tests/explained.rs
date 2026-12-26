use drakeflake_render::PackageAttr;

use super::*;

fn explained(output: &str, plan: ManagedState) -> Explained {
    let hub = Hub::default();
    let nix = hub.nix();
    let around = Surroundings {
        exec: nix.context(),
        flake_dir: None,
        plan: Arc::new(plan),
        managed_file: Some("/home/alice/system/drakeflake.nix".into()),
    };

    Explained::new(explain(output).unwrap(), &around)
}

fn plan_with(packages: &[&str]) -> ManagedState {
    ManagedState {
        packages: packages.iter().map(|attr| (*attr).into()).collect(),
        ..ManagedState::default()
    }
}

#[test]
fn a_failed_build_is_matched_with_the_packages_of_the_plan() {
    let output = "error: Cannot build '/nix/store/aaaa-demo-tool-1.0.drv'.\n       Reason: builder failed with exit code 1.\n       Last 1 log lines:\n       > boom\n";

    let found = explained(output, plan_with(&["hello", "kdePackages.demo-tool"]));
    assert_eq!(found.name, "demo-tool-1.0");
    assert_eq!(
        found.packages,
        ["kdePackages.demo-tool"].map(PackageAttr::from)
    );
    assert_eq!(found.derivation, "/nix/store/aaaa-demo-tool-1.0.drv");
    assert_eq!(found.lines, ["boom"]);

    assert_eq!(
        explained(output, plan_with(&["demo"])).packages,
        [""; 0].map(PackageAttr::from)
    );
}

#[test]
fn a_collision_names_both_packages() {
    let output = "error: Cannot build '/nix/store/a-path.drv'.\n       Reason: builder failed with exit code 25.\n       Last 1 log lines:\n       > pkgs.buildEnv error: collision between `/nix/store/b-vim-9.1/bin/vi' and `/nix/store/c-neovim-0.11/bin/vi'\n";
    let found = explained(output, plan_with(&["neovim"]));

    assert_eq!(found.names, ["vim-9.1", "neovim-0.11"]);
    assert_eq!(found.packages, ["neovim"].map(PackageAttr::from));
}

#[test]
fn an_assertion_about_a_removed_option_names_it() {
    let output = "error:\n       Failed assertions:\n       - The option definition `sound.enable' in `/nix/store/a-source/x.nix' no longer has any effect; please remove it.\n       - Set `services.demo.user' too.\n";

    assert_eq!(explained(output, plan_with(&[])).name, "sound.enable");

    let other = "error:\n       Failed assertions:\n       - Set `services.demo.user' too.\n";
    assert_eq!(explained(other, plan_with(&[])).name, "services.demo.user");
}

#[test]
fn only_the_generated_file_can_be_added_to_git() {
    let output = |file: &str| {
        format!(
            "error: Path '{file}' in the repository \"/home/alice/system\" is not tracked by Git."
        )
    };

    assert!(explained(&output("drakeflake.nix"), plan_with(&[])).managed);
    assert!(!explained(&output("own.nix"), plan_with(&[])).managed);
}

#[test]
fn a_full_disk_says_how_much_is_free() {
    let found = explained(
        "error: writing to file: No space left on device",
        plan_with(&[]),
    );

    assert_eq!(found.key, "disk-full");
    assert!(found.free_bytes.is_some());
}

#[test]
fn a_known_check_gets_a_card_and_an_unknown_one_none() {
    let hub = Hub::default();
    let nix = hub.nix();
    let around = Surroundings::new(hub.session(), nix.context(), None);

    let known = of_check("error: undefined variable 'x'\nat «string»:1:2:", &around).unwrap();
    assert_eq!((known.key, known.places.len()), ("undefined-variable", 0));

    assert!(of_check("error: boom", &around).is_none());
    assert!(of_check("not a valid value", &around).is_none());
}

#[test]
fn a_failed_load_can_be_tried_again() {
    let hub = Hub::default();
    let nix = hub.nix();
    let around = Surroundings::new(hub.session(), nix.context(), None);

    let message = of_load(Some("error: boom"), &around);
    let Some(ConsoleMsg::Explain(ExplainMsg::Load(Some(found)))) = message else {
        panic!("{message:?}");
    };

    assert_eq!((found.key, &*found.retry), ("unknown", "load"));
    assert!(of_load(None, &around).is_none());
}
