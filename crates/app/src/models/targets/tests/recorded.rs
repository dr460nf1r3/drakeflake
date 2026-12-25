use super::*;
use crate::models::recorded;

#[test]
fn the_model_is_recorded() {
    let Fixture { model, _dir } = fixture(Arc::default());
    assert_eq!(model.add(fields("Lab", "/srv/lab", "alpha")), "");

    let targets = model.targets();
    recorded::check("targets", &[("targets", json!([targets[1]]))]);
}
