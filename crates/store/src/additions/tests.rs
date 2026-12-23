use super::*;

fn index(names: &[&str]) -> OptionIndex {
    OptionIndex::from_entries(
        names
            .iter()
            .map(|name| OptionDecl {
                name: (*name).into(),
                templated: name.contains('<'),
                ..OptionDecl::default()
            })
            .collect(),
    )
}

fn names(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn found(older: &[&str], added: &[&str], set: &[&str], packages: &[&str]) -> Vec<(String, Reason)> {
    let newer = index(&[older, added].concat());
    let older = names(older);
    let side = OptionSide {
        prefix: "",
        newer: &newer,
        older: &older,
        set: set.to_vec(),
    };

    additions(&[side], &names(packages))
        .into_iter()
        .map(|addition| (addition.name.to_string(), addition.reason))
        .collect()
}

fn in_use(name: &str, module: &str) -> (String, Reason) {
    (name.to_owned(), Reason::InUse(module.to_owned()))
}

#[test]
fn a_new_option_shows_only_in_a_module_that_is_used() {
    let older = ["programs.git.enable", "programs.vim.enable"];
    let added = ["programs.git.lfs.skip", "programs.vim.theme"];

    assert_eq!(
        found(&older, &added, &["programs.git.enable"], &[]),
        [in_use("programs.git.lfs.skip", "programs.git")]
    );
}

#[test]
fn a_group_without_a_switch_counts_but_a_whole_area_does_not() {
    let older = ["boot.loader.timeout", "networking.hostName"];
    let added = ["boot.loader.quiet", "networking.nickName"];

    assert_eq!(
        found(&older, &added, &older, &[]),
        [in_use("boot.loader.quiet", "boot.loader")]
    );
}

#[test]
fn a_new_option_of_an_unused_module_inside_a_used_one_is_left_out() {
    let older = ["services.web.enable", "services.web.sso.enable"];

    assert_eq!(
        found(
            &older,
            &["services.web.sso.realm"],
            &["services.web.enable"],
            &[]
        ),
        []
    );
}

#[test]
fn a_new_module_is_one_entry_with_its_reason() {
    let older = [
        "programs.claude-code.enable",
        "programs.vim.enable",
        "services.web.enable",
    ];

    let added = [
        "programs.claude-desktop.enable",
        "programs.claude-desktop.settings",
        "programs.helix.enable",
        "programs.zed.enable",
        "services.web.cache.enable",
        "services.web.cache.size",
    ];

    let set = ["programs.claude-code.enable", "services.web.enable"];

    assert_eq!(
        found(&older, &added, &set, &["helix"]),
        [
            in_use("services.web.cache.enable", "services.web"),
            (
                "programs.helix.enable".to_owned(),
                Reason::Installed("helix".to_owned())
            ),
            (
                "programs.claude-desktop.enable".to_owned(),
                Reason::Related("programs.claude-code".to_owned())
            ),
        ]
    );
}

#[test]
fn the_entry_of_a_module_counts_its_other_options() {
    let newer = index(&[
        "programs.zed.enable",
        "programs.zed.package",
        "programs.zed.theme",
    ]);

    let side = OptionSide {
        prefix: "",
        newer: &newer,
        older: &BTreeSet::new(),
        set: Vec::new(),
    };

    assert_eq!(additions(&[side], &names(&["zed"]))[0].more, 2);
}

#[test]
fn a_word_that_many_modules_share_relates_nothing() {
    let older = [
        "services.a-server.enable",
        "services.b-server.enable",
        "services.c-server.enable",
        "services.d-server.enable",
    ];

    assert_eq!(
        found(
            &older,
            &["services.e-server.enable"],
            &["services.a-server.enable"],
            &[]
        ),
        []
    );
}

#[test]
fn a_module_of_the_system_relates_to_the_same_one_of_a_user() {
    let prefix = "home-manager.users.alice.";
    let (system, home) = (
        index(&["programs.fd.enable"]),
        index(&["home-manager.users.alice.programs.fd.enable"]),
    );

    let known = names(&["home-manager.users.alice.programs.fd.enable"]);
    let sides = [
        OptionSide {
            prefix: "",
            newer: &system,
            older: &BTreeSet::new(),
            set: Vec::new(),
        },
        OptionSide {
            prefix,
            newer: &home,
            older: &known,
            set: vec!["home-manager.users.alice.programs.fd.enable"],
        },
    ];

    let found = additions(&sides, &BTreeSet::new());

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name, "programs.fd.enable");
    assert_eq!(found[0].reason, Reason::Related("programs.fd".to_owned()));
}

#[test]
fn templates_are_left_out() {
    let older = ["services.web.enable"];

    assert_eq!(
        found(&older, &["services.web.hosts.<name>.root"], &older, &[]),
        []
    );
}
