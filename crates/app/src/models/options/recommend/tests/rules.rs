use super::*;

/// A state of the system, and the rule it brings up with the option that is staged.
type Case<'a> = (&'a str, System, Option<(&'a str, &'a str)>);

fn check(cpu: &str, cases: Vec<Case<'_>>) {
    for (name, system, expected) in cases {
        let shown = system.shown(cpu, &[]);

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
            assert!(system.shown(cpu, &[option]).is_empty(), "{name}, touched");
        }
    }
}

#[test]
fn a_linux_system_is_asked_for_what_is_off() {
    let linux = || healthy(LINUX);
    let copies = Some(("optimise", AUTO_OPTIMISE));

    check(
        "",
        vec![
            ("healthy", linux(), None),
            ("no manual", linux().off([MANUAL]), Some(("manual", MANUAL))),
            ("manual not known", linux().unknown(MANUAL), None),
            ("no nh", linux().off([NH]), Some(("nh", NH))),
            ("nh not known", linux().unknown(NH), None),
            ("copies in the store", linux().off([AUTO_OPTIMISE]), copies),
            ("no schedule", linux().off([OPTIMISE]), None),
        ],
    );
}

#[test]
fn a_mac_is_asked_for_a_schedule_where_nix_belongs_to_it() {
    let mac = || healthy(MAC);
    let schedule = Some(("optimise-schedule", OPTIMISE));

    check(
        "",
        vec![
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
        ],
    );
}

#[test]
fn a_cleaner_is_asked_for_when_nothing_cleans_up() {
    let linux = || healthy(LINUX);
    let dirty = || linux().off([COLLECT, NH_CLEAN]);
    let without_nh = || linux().off([COLLECT]).without(NH);
    let mac = healthy(MAC).off([COLLECT, NH_CLEAN]);
    let clean = Some(("clean", NH_CLEAN));

    check(
        "",
        vec![
            ("nothing", dirty(), clean),
            ("nothing on a Mac", mac, clean),
            ("Nix does", linux().off([NH_CLEAN]), None),
            ("nh does", linux().off([COLLECT]), None),
            ("nh not known", dirty().unknown(NH), None),
            ("nothing, no nh", without_nh(), Some(("gc", COLLECT))),
            ("Nix does, no nh", linux().without(NH), None),
            ("foreign Nix, no nh", without_nh().off([NIX]), None),
        ],
    );
}

#[test]
fn hardware_options_need_the_processor_of_this_computer() {
    let linux = || healthy(LINUX);
    let no_firmware = || linux().off([FIRMWARE, ALL_FIRMWARE]);
    let all_firmware = || linux().off([FIRMWARE]).set(ALL_FIRMWARE, true);
    let old_microcode = || linux().off([AMD_MICROCODE, INTEL_MICROCODE]);
    let firmware = Some(("firmware", FIRMWARE));

    for (cpu, microcode) in [("amd", AMD_MICROCODE), ("intel", INTEL_MICROCODE)] {
        check(
            cpu,
            vec![
                ("no firmware", no_firmware(), firmware),
                ("all firmware", all_firmware(), None),
                ("microcode", old_microcode(), Some(("microcode", microcode))),
                ("not this one", old_microcode().set(microcode, true), None),
            ],
        );
    }

    check(
        "",
        vec![
            ("no firmware elsewhere", no_firmware(), None),
            ("old microcode elsewhere", old_microcode(), None),
        ],
    );
}
