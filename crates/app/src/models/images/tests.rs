use std::path::PathBuf;

use super::ImagesModel;
use crate::hub::ImagesMsg;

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
