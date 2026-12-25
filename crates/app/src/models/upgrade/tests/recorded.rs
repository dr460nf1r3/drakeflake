use super::*;
use crate::models::recorded;

#[test]
fn the_model_is_recorded() {
    let mut model = model_with_report();
    let report = model.report.as_mut().unwrap();
    report.notices[0].1.push(Location {
        file: "/flake/hosts/alpha.nix".into(),
        line: 3,
        display: "hosts/alpha.nix".to_owned(),
        local: true,
    });

    recorded::check(
        "upgrade",
        &[("rows", model.rows()), ("new_options", model.new_options())],
    );
}
