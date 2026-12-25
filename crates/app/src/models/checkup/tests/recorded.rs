use super::*;
use crate::models::recorded;

#[test]
fn the_model_is_recorded() {
    let mut model = checked(vec![
        finding(
            Kind::RepeatedPackage {
                file: "b.nix".to_owned(),
                line: 4,
            },
            Some(Fix::DeadCode),
        ),
        finding(
            Kind::Useless(Useless {
                reason: Reason::SetTwice(vec!["b.nix".to_owned()]),
                remark: Some(Remark::Goes),
                refusal: None,
            }),
            None,
        ),
        finding(Kind::Lint, None),
    ]);

    let reply = model.planning.pretend((), Ok(plan()));
    model.handle(CheckupMsg::Planned(reply));

    recorded::check(
        "checkup",
        &[
            ("rows", model.rows()),
            ("missing", model.missing()),
            ("problems", model.problems()),
            ("plan", model.plan()),
            ("useless", model.useless()),
        ],
    );
}
