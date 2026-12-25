use super::loaded;
use crate::models::recorded;

#[test]
fn the_model_is_recorded() {
    let model = loaded();

    recorded::check(
        "functions",
        &[
            ("source", model.source()),
            ("namespaces", model.namespaces()),
            ("kinds", model.kinds()),
            (
                "details",
                model.details("lib.strings.concatStrings".to_owned()),
            ),
            ("details", model.details("lib.gone".to_owned())),
            ("top", model.top("concat".to_owned(), 5)),
        ],
    );
}
