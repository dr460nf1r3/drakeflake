use std::collections::BTreeSet;

use drakeflake_state::ManagedState;

/// What the generated file takes from other sources, as the history and the commit message name it.
pub fn taken(state: &ManagedState) -> BTreeSet<String> {
    let packages = state
        .pinned
        .iter()
        .map(|(attr, package)| format!("package {attr} from {}", package.from.label()));

    let modules = state
        .modules
        .iter()
        .map(|path| format!("nixos-hardware module {path}"));

    let users = state
        .home_packages
        .iter()
        .chain(&state.user_packages)
        .flat_map(|(user, attrs)| {
            attrs
                .iter()
                .map(move |attr| format!("package {attr} for {user}"))
        });

    let flake_modules = state.flake_modules.iter().map(|module| {
        format!(
            "module {}.{} of {}",
            module.kind(),
            module.name(),
            module.input()
        )
    });

    let unfree = state
        .unfree_names()
        .map(|name| format!("exception for the unfree package {name}"));

    let every = state
        .allows_every_unfree()
        .then(|| "exception for all unfree packages".to_owned());

    let insecure = state
        .permitted_insecure
        .iter()
        .map(|name| format!("exception for the insecure package {name}"));

    packages
        .chain(modules)
        .chain(flake_modules)
        .chain(users)
        .chain(unfree)
        .chain(every)
        .chain(insecure)
        .collect()
}

/// The label and both short revisions of each source with another revision.
pub fn moved<'a>(
    before: &'a ManagedState,
    after: &'a ManagedState,
) -> impl Iterator<Item = (String, &'a str, &'a str)> {
    after.sources.iter().filter_map(|(origin, pin)| {
        let old = before.sources.get(origin)?;
        (old.rev != pin.rev).then(|| (origin.label(), old.rev.short(), pin.rev.short()))
    })
}
