use drakeflake_closure::{Change, LastBuilds, StoreName, Upcoming};
use drakeflake_flake::lock::{NestedInput, Pin};

use super::*;
use crate::hub::UpdatePreview;
use crate::hub::guided::Compared;
use crate::hub::preview::Moved;
use crate::models::recorded;

const REV: &str = "0123456789abcdef0123456789abcdef01234567";

fn input(name: &str) -> LockedInput {
    LockedInput {
        name: name.to_owned(),
        rev: Some(REV.to_owned()),
        last_modified: Some(1),
        pin: Pin::Fixed("nixos-26.11".to_owned()),
        nested: vec![NestedInput {
            name: "nixpkgs".to_owned(),
            ..NestedInput::default()
        }],
        ..LockedInput::default()
    }
}

fn checks() -> Vec<(LockedInput, UpdateCheck)> {
    let checks = [
        UpdateCheck::UpToDate,
        UpdateCheck::Available {
            rev: REV.to_owned(),
            compare_url: Some("https://example.org/compare".to_owned()),
            lock_url: None,
        },
        UpdateCheck::NotCheckable {
            reason: "a local path",
        },
        UpdateCheck::Failed {
            error: "offline".to_owned(),
        },
    ];

    ["nixpkgs", "home", "own", "extra"]
        .map(input)
        .into_iter()
        .zip(checks)
        .collect()
}

fn preview() -> UpdatePreview {
    UpdatePreview {
        moved: vec![
            Moved {
                input: "nixpkgs".to_owned(),
                from: Some(REV.to_owned()),
                to: Some(REV.to_owned()),
            },
            Moved {
                input: "own".to_owned(),
                from: None,
                to: None,
            },
        ],
        upcoming: Upcoming {
            built: vec![StoreName::of("/nix/store/a-zfs-2.5.0")],
            derivations: vec!["/nix/store/a-zfs-2.5.0.drv".to_owned()],
            fetched: Vec::new(),
            download: "6.9 MiB".to_owned(),
            unpacked: "20 MiB".to_owned(),
        },
        changes: Some(vec![Change {
            name: "zfs".to_owned(),
            old: vec!["2.4.0".to_owned()],
            new: vec!["2.5.0".to_owned()],
            built: true,
        }]),
        last_builds: LastBuilds::default(),
    }
}

#[test]
fn the_model_is_recorded() {
    let mut model = InputsModel::default();
    let bare = model.guided();

    let failed = preview::failed(&Unanswered::Failed(PreviewError::NotLocal));
    model.preview = preview::json_of(&preview());
    model.flake = "/flake".to_owned();
    let checks = checks();
    model.handle(lock_of(
        "/flake",
        checks.iter().map(|(input, _)| input.clone()).collect(),
    ));
    model.handle(InputsMsg::Checks {
        flake: "/flake".to_owned(),
        checks,
    });

    let guided = [None, Some(recorded::ports())].map(|firewall| {
        let impact = Box::new(recorded::impact(firewall));
        model.guided = Guided::default();
        model.guided.handle(GuidedMsg::At(Step::Update));
        model
            .guided
            .handle(GuidedMsg::Ready(Compared::Impact(impact)));

        model.guided()
    });

    let [closed, opened] = guided;

    let mut examples = vec![
        ("inputs", model.inputs()),
        ("preview", model.preview()),
        ("preview", failed),
        ("preview", Value::Null),
        ("guided", closed),
        ("guided", opened),
        ("guided", bare),
    ];

    examples.extend(adding::tests::every_form(&model.inputs).map(|form| ("adding", form)));
    examples.extend(caches::tests::every_form().map(|form| ("caches", form)));
    recorded::check("inputs", &examples);
}
