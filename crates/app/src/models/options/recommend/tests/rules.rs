use super::*;

/// A state of the system, and the rule it brings up with the option that is staged.
type Case<'a> = (&'a str, System, Option<(&'a str, &'a str)>);

fn check(cases: Vec<Case<'_>>) {
    for (name, system, expected) in cases {
        let shown = system.shown(&[]);

        let staged: Vec<_> = shown
            .iter()
            .map(|item| {
                (
                    item["key"].as_str().unwrap(),
                    item["option"].as_str().unwrap(),
                )
            })
            .collect();

        assert_eq!(staged, Vec::from_iter(expected), "{name}");

        if let Some((_, option)) = expected {
            assert_eq!(shown[0]["input"], json!("true"), "{name}");
            assert!(system.shown(&[option]).is_empty(), "{name}, touched");
        }
    }
}

#[test]
fn a_linux_system_is_asked_for_what_is_off() {
    let linux = || healthy(LINUX);
    let copies = Some(("optimise", AUTO_OPTIMISE));

    check(vec![
        ("healthy", linux(), None),
        ("no manual", linux().off([MANUAL]), Some(("manual", MANUAL))),
        ("manual not known", linux().unknown(MANUAL), None),
        ("no nh", linux().off([NH]), Some(("nh", NH))),
        ("nh not known", linux().unknown(NH), None),
        ("copies in the store", linux().off([AUTO_OPTIMISE]), copies),
        ("no schedule", linux().off([OPTIMISE]), None),
        ("no direnv", linux().off([DIRENV]), Some(("direnv", DIRENV))),
    ]);
}

#[test]
fn a_mac_is_asked_for_a_schedule_where_nix_belongs_to_it() {
    let mac = || healthy(MAC);
    let schedule = Some(("optimise-schedule", OPTIMISE));

    check(vec![
        ("healthy", mac(), None),
        ("no schedule", mac().off([OPTIMISE]), schedule),
        ("own Nix", mac().off([OPTIMISE]).set(NIX, true), schedule),
        (
            "Nix not known",
            mac().off([OPTIMISE]).unknown(NIX),
            schedule,
        ),
        ("foreign Nix", mac().off([OPTIMISE, NIX]), None),
        ("the refused option", mac().off([AUTO_OPTIMISE]), None),
    ]);
}

#[test]
fn a_cleaner_is_asked_for_when_nothing_cleans_up() {
    let linux = || healthy(LINUX);
    let dirty = || linux().off([COLLECT, NH_CLEAN]);
    let without_nh = || linux().off([COLLECT]).without(NH);
    let mac = healthy(MAC).off([COLLECT, NH_CLEAN]);
    let clean = Some(("clean", NH_CLEAN));

    check(vec![
        ("nothing", dirty(), clean),
        ("nothing on a Mac", mac, clean),
        ("Nix does", linux().off([NH_CLEAN]), None),
        ("nh does", linux().off([COLLECT]), None),
        ("nh not known", dirty().unknown(NH), None),
        ("nothing, no nh", without_nh(), Some(("gc", COLLECT))),
        ("Nix does, no nh", linux().without(NH), None),
        ("foreign Nix, no nh", without_nh().off([NIX]), None),
    ]);
}
