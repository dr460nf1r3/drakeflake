use std::path::PathBuf;

use super::ImagesModel;
use crate::hub::ImagesMsg;

fn formats(host: Option<&str>, name: &str) -> ImagesMsg {
    ImagesMsg::Formats {
        host: host.map(str::to_owned),
        result: Ok(vec![name.to_owned()]),
    }
}

#[test]
fn only_the_formats_of_the_last_request_are_shown() {
    let mut model = ImagesModel::default();
    model.load_formats("alpha".to_owned());
    model.load_formats("beta".to_owned());

    model.handle(formats(Some("beta"), "iso"));
    model.handle(formats(Some("alpha"), "azure"));
    assert_eq!(model.formats, ["iso"]);
    assert!(!model.loading());

    model.handle(ImagesMsg::Reset);
    assert_eq!(model.formats(), serde_json::json!([]));
}

#[test]
fn saving_waits_for_a_built_image() {
    let mut model = ImagesModel::default();
    model.save("/tmp/out.iso".to_owned());
    assert!(!model.saving());
    assert_eq!(
        (model.file(), model.format()),
        (String::new(), String::new())
    );

    model.handle(ImagesMsg::Built {
        format: "iso".to_owned(),
        file: PathBuf::from("/nix/store/x-image/image.iso"),
    });
    assert_eq!(
        (model.file(), model.format()),
        ("/nix/store/x-image/image.iso".to_owned(), "iso".to_owned())
    );
}
