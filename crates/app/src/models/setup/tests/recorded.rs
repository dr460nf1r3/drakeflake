use super::*;
use crate::models::recorded;

#[test]
fn the_model_is_recorded() {
    let picked = |outcome| {
        picked_value(
            1,
            Picked {
                purpose: "flake".to_owned(),
                outcome,
            },
        )
    };

    let mut model = SetupModel::default();
    let nothing = model.picked();
    post(
        &mut model,
        SetupMsg::FlakeCandidates(vec![PathBuf::from("/etc/nixos")]),
    );

    recorded::check(
        "setup",
        &[
            ("flake_candidates", model.flake_candidates()),
            ("picked", nothing),
            ("picked", picked(Choice::Chosen("/etc/nixos".into()))),
            (
                "picked",
                picked(Choice::Unavailable("no portal".to_owned())),
            ),
        ],
    );
}
