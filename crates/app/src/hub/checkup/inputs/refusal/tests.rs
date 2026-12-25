use super::*;

#[test]
fn a_module_needs_the_right_system_and_home_manager() {
    let host = |takes_inputs, has_home_manager| ModuleArgs {
        files: Vec::new(),
        takes_inputs,
        has_home_manager,
    };

    let asked = |args: &ModuleArgs, module: &str| {
        reason(SystemKind::NixOs, args, &[module.parse().unwrap()])
    };

    let all = host(true, true);
    assert_eq!(asked(&all, "a:nixosModules:b"), None);
    assert_eq!(asked(&all, "a:homeModules:b"), None);
    assert_eq!(asked(&all, "a:darwinModules:b"), Some(Reason::OtherSystem));
    assert_eq!(
        asked(&host(true, false), "a:homeManagerModules:b"),
        Some(Reason::NoHomeManager)
    );
    assert_eq!(
        asked(&host(false, true), "a:nixosModules:b"),
        Some(Reason::NoInputs)
    );
}

#[test]
fn a_home_module_is_pasted_where_the_users_share_it() {
    let modules = ["a:nixosModules:b", "a:homeModules:x.y"].map(|module| module.parse().unwrap());

    assert_eq!(
        import_lines(SystemKind::NixOs, &modules),
        "imports = [ inputs.a.nixosModules.b ];\nhome-manager.sharedModules = [ inputs.a.homeModules.\"x.y\" ];"
    );
}
