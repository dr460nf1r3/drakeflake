use super::*;

/// Names from the `flake.nix` of nixos-hardware.
const NAMES: [&str; 40] = [
    "apple-macbook-pro",
    "apple-macbook-pro-11-4",
    "apple-macbook-pro-14-1",
    "asus-battery",
    "asus-pro-ws-x570-ace",
    "asus-rog-strix-g513im",
    "asus-rog-strix-g733qs",
    "asus-zephyrus-ga402",
    "common-cpu-amd",
    "common-cpu-intel",
    "common-cpu-intel-cpu-only",
    "common-pc-laptop",
    "dell-xps-13-9310",
    "dell-xps-15-9520",
    "dell-xps-15-9520-nvidia",
    "framework",
    "framework-13-7040-amd",
    "framework-13th-gen-intel",
    "framework-16-7040-amd",
    "hp-elitebook-845g7",
    "hp-elitebook-845g8",
    "intel-nuc-8i7beh",
    "lenovo-ideapad-slim-5",
    "lenovo-legion-15ach6",
    "lenovo-legion-15ach6h",
    "lenovo-legion-15ach6h-hybrid",
    "lenovo-thinkpad",
    "lenovo-thinkpad-t14",
    "lenovo-thinkpad-t14-amd-gen3",
    "lenovo-thinkpad-t14-intel-gen1",
    "lenovo-thinkpad-t14s",
    "lenovo-thinkpad-t480",
    "lenovo-thinkpad-t480s",
    "lenovo-thinkpad-x1",
    "lenovo-thinkpad-x1-9th-gen",
    "lenovo-thinkpad-x1-yoga",
    "lenovo-thinkpad-x1-yoga-7th-gen",
    "microsoft-surface-go",
    "microsoft-surface-laptop-amd",
    "microsoft-surface-pro-9",
];

fn suggested(vendor: &str, model: &str, cpu: Cpu) -> Vec<&'static str> {
    let modules: Vec<Module> = NAMES
        .iter()
        .map(|&name| Module {
            name: name.to_owned(),
            path: name.parse().unwrap(),
        })
        .collect();

    let machine = Machine {
        vendor: vendor.to_owned(),
        model: model.to_owned(),
        board: String::new(),
        cpu: Some(cpu),
    };

    let found = fitting(&machine, &modules);

    NAMES
        .into_iter()
        .filter(|name| found.iter().any(|module| module.name == *name))
        .collect()
}

#[test]
fn a_model_finds_its_module() {
    let asus = "ASUSTeK COMPUTER INC.";

    for (vendor, model, cpu, expected) in [
        ("LENOVO", "ThinkPad T480", Cpu::Intel, "thinkpad-t480"),
        ("LENOVO", "ThinkPad T14 Gen 3", Cpu::Amd, "t14-amd-gen3"),
        ("LENOVO", "ThinkPad X1 Carbon 9th", Cpu::Intel, "x1-9th-gen"),
        (
            "LENOVO",
            "ThinkPad X1 Yoga Gen 7",
            Cpu::Intel,
            "yoga-7th-gen",
        ),
        ("Dell Inc.", "XPS 13 9310", Cpu::Intel, "dell-xps-13-9310"),
        (
            "Framework",
            "Laptop 13 (AMD Ryzen 7040Series)",
            Cpu::Amd,
            "13-7040-amd",
        ),
        (
            "Framework",
            "Laptop (13th Gen Intel Core)",
            Cpu::Intel,
            "13th-gen-intel",
        ),
        ("HP", "HP EliteBook 845 G8 Notebook PC", Cpu::Amd, "845g8"),
        (
            asus,
            "ROG Strix G513IM_G513IM",
            Cpu::Amd,
            "asus-rog-strix-g513im",
        ),
        (
            "Apple Inc.",
            "MacBookPro14,1",
            Cpu::Intel,
            "macbook-pro-14-1",
        ),
        (
            "Intel(R) Client Systems",
            "NUC8i7BEH",
            Cpu::Intel,
            "nuc-8i7beh",
        ),
        (
            "Microsoft Corporation",
            "Surface Pro 9",
            Cpu::Intel,
            "surface-pro-9",
        ),
    ] {
        let found = suggested(vendor, model, cpu);

        assert_eq!(found.len(), 1, "{model}: {found:?}");
        assert!(found[0].ends_with(expected), "{model}: {found:?}");
    }
}

#[test]
fn variants_of_a_model_are_left_to_the_user() {
    assert_eq!(
        suggested("Dell Inc.", "XPS 15 9520", Cpu::Intel),
        ["dell-xps-15-9520", "dell-xps-15-9520-nvidia"]
    );
    assert_eq!(
        suggested("LENOVO", "Legion 5 15ACH6H", Cpu::Amd),
        ["lenovo-legion-15ach6h", "lenovo-legion-15ach6h-hybrid"]
    );
}

#[test]
fn a_near_miss_gets_no_module_of_another_model() {
    for (vendor, model) in [
        ("LENOVO", "ThinkPad T14 Gen 4"),
        ("LENOVO", "ThinkPad T14 Gen 1"),
        ("LENOVO", "ThinkPad X1 Carbon 5th"),
        ("LENOVO", "IdeaPad Slim 5 14IMH9"),
        ("LENOVO", ""),
        ("Dell Inc.", "XPS 13 9305"),
        ("ASUSTeK COMPUTER INC.", "ROG Strix G16 G614FR_G614FR"),
        ("Microsoft Corporation", "Surface Laptop 3"),
        ("Micro-Star International Co., Ltd.", "MS-7C91"),
    ] {
        assert_eq!(
            suggested(vendor, model, Cpu::Amd),
            ["common-cpu-amd"],
            "{model}"
        );
    }
}
