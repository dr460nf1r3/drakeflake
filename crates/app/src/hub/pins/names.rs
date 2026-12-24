use std::collections::BTreeSet;

use drakeflake_plan::ManagedState;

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

    packages.chain(modules).collect()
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
