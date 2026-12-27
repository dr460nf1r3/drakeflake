use drakeflake_git::Revision;

use super::super::{comparison, keepers, timeline, upstream, *};
use crate::hub::cleanup::StoreSpace;
use crate::hub::generations::Generation;
use crate::models::recorded;

fn generation(id: u32) -> Generation {
    Generation {
        id,
        path: format!("/nix/var/nix/profiles/system-{id}-link").into(),
        date: Some(1_750_000_000),
        version: Some("26.11".to_owned()),
        kernel: Some("6.12.8".to_owned()),
        specialisations: vec!["gaming".to_owned()],
        current: true,
        running: true,
        running_specialisation: Some("gaming".to_owned()),
        booted: false,
    }
}

fn model() -> GenerationsModel {
    let mut model = GenerationsModel::default();
    model.generations.value = Some(Listing {
        generations: vec![
            generation(2),
            Generation {
                running_specialisation: None,
                ..generation(1)
            },
        ],
        of_this_host: true,
        version: Some("26.11".to_owned()),
    });
    model.usage.value = Some(Usage {
        space: Some(StoreSpace {
            total: 100,
            free: 40,
        }),
        generations: 2,
        tried: 1,
    });
    model.history.value = Some(vec![HistoryEntry {
        file: "/state/backup/drakeflake.nix".into(),
        saved: Some(1_750_000_000),
        options: 3,
        packages: 1,
        changes: vec!["networking.hostName".to_owned()],
    }]);

    model.timeline = timeline::tests::known();
    model.kept = keepers::tests::kept();
    model.compared = comparison::tests::compared();
    model.compared.revisions_arrived(vec![Revision {
        hash: "0123456789abcdef".to_owned(),
        short: "0123456".to_owned(),
        date: 1_740_000_000,
        subject: "feat: a host".to_owned(),
    }]);

    let origin = upstream::tests::origin(Some((0, 1)));
    model.git = upstream::tests::followed(upstream::tests::on_main(Some(origin)));
    model
}

#[test]
fn the_model_is_recorded() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().canonicalize().unwrap();
    let cleaned = recorded::moved(&keepers::tests::cleaned(&folder), &folder);
    let model = model();
    let bare = GenerationsModel::default();

    recorded::check(
        "generations",
        &[
            ("generations", model.generations()),
            ("running", model.running()),
            ("running", bare.running()),
            ("cleanup_info", model.cleanup_info()),
            ("cleanup_info", bare.cleanup_info()),
            ("history", model.history()),
            ("keepers", model.keepers()),
            ("keepers", bare.keepers()),
            ("revisions", model.revisions()),
            ("comparison", model.comparison()),
            ("comparison", bare.comparison()),
            ("git_status", model.git_status()),
            ("git_status", bare.git_status()),
            ("package_history", model.package_history("git".to_owned())),
            ("cleanup_preview", cleaned),
            ("cleanup_preview", bare.cleanup_preview(1, 1, true)),
        ],
    );
}
