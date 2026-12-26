//! Measures the tree on the system that this machine runs. It only reads the store.

use std::time::Instant;

use super::*;

fn timed(what: &str, model: &mut DependenciesModel, work: impl FnOnce(&mut DependenciesModel)) {
    let start = Instant::now();
    work(model);
    eprintln!("{what}: {:.1?}, {} rows", start.elapsed(), model.rows.len());
}

#[test]
#[ignore = "needs a machine that runs NixOS"]
fn the_tree_of_this_machine_opens_fast() {
    let hub = Hub::default();
    let roots = drakeflake_closure::roots(None);
    let mut model = DependenciesModel::default();

    timed("read", &mut model, |model| {
        let closure = drakeflake_closure::read(hub.nix().context(), &roots, None).unwrap();
        model.running = Some(Arc::new(closure));
    });

    let root = roots[0].to_str().unwrap().to_owned();
    timed("root", &mut model, |model| model.begin(root));

    for way in ["needs", "kept"] {
        timed(way, &mut model, |model| model.show_way(way.to_owned()));
        timed("open a row", &mut model, |model| model.toggle(1));
        timed("search", &mut model, |model| {
            model.search("lib".to_owned());
        });
    }

    timed("needed by, for glibc", &mut model, |model| {
        model.begin_named("glibc".to_owned(), String::new(), false);
    });
    timed("the next 50", &mut model, |model| model.toggle(51));
    timed("the ways to the root", &mut model, |model| {
        model.lead_to(roots[0].to_str().unwrap().to_owned());
    });

    assert_ne!(model.row_count(), 0_i32);
}
