use super::*;
use crate::models::recorded;

#[test]
fn the_model_is_recorded() {
    let mut model = ImagesModel::default();
    let reply = model.request.pretend((), Ok(vec!["iso".to_owned()]));
    model.handle(ImagesMsg::Formats(reply));

    recorded::check("images", &[("formats", model.formats())]);
}
