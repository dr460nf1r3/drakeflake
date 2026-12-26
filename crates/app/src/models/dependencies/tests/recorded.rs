use super::*;
use crate::models::recorded;

#[test]
fn the_model_is_recorded() {
    let mut model = model(0);
    model.begin(LIB.to_owned());

    recorded::check(
        "dependencies",
        &[
            ("search", model.search("app".to_owned())),
            ("uses", model.uses(APP.to_owned())),
        ],
    );
}
