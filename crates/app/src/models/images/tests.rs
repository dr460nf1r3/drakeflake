mod recorded;

use std::path::PathBuf;

use super::ImagesModel;
use crate::hub::ImagesMsg;

#[test]
fn only_the_formats_of_the_last_request_are_shown() {
    let mut model = ImagesModel::default();
    let alpha = model.request.pretend((), Ok(vec!["azure".to_owned()]));
    let beta = model.request.pretend((), Ok(vec!["iso".to_owned()]));

    model.handle(ImagesMsg::Formats(beta));
    model.handle(ImagesMsg::Formats(alpha));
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
        host: "box".to_owned(),
        file: PathBuf::from("/nix/store/x-image/image.iso"),
        efi: false,
    });
    assert_eq!(
        (model.file(), model.format()),
        ("/nix/store/x-image/image.iso".to_owned(), "iso".to_owned())
    );
}

#[test]
fn a_vm_that_did_not_start_is_forgotten_with_the_next_image() {
    let mut model = ImagesModel::default();
    model.handle(ImagesMsg::NotStarted);
    assert!(model.not_started());

    model.handle(ImagesMsg::Built {
        format: "iso".to_owned(),
        host: "box".to_owned(),
        file: PathBuf::from("/nix/store/x-image/image.iso"),
        efi: false,
    });
    assert!(!model.not_started());
}

#[test]
fn a_failed_build_is_named_and_leaves_no_image_to_save() {
    let mut model = ImagesModel::default();
    model.handle(ImagesMsg::Failed {
        format: "iso".to_owned(),
        host: "box".to_owned(),
    });

    assert!(model.failed());
    assert_eq!(
        (model.format(), model.host(), model.file()),
        ("iso".to_owned(), "box".to_owned(), String::new())
    );
}
