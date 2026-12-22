use super::*;
use crate::hub::PreviewError;

fn target(host: &str) -> Target {
    Target {
        flake: "/etc/nixos".to_owned(),
        host: host.into(),
        ..Target::default()
    }
}

fn shown(host: &str) -> UpgradeMsg {
    UpgradeMsg::Shown {
        target: Some(target(host)),
        next_release: Some("26.05".to_owned()),
    }
}

fn model_with_report() -> UpgradeModel {
    let mut model = UpgradeModel::default();
    model.handle(shown("alpha"));
    model.handle(UpgradeMsg::Checked(Ok(UpgradeReport {
        basis: Basis::Newest,
        notices: vec![(
            Notice {
                problem: Problem::Option {
                    name: "a.old".into(),
                    files: Vec::new(),
                    fix: Fix::Rename("a.new".into()),
                },
                text: String::new(),
                blocks: false,
            },
            Vec::new(),
        )],
    })));
    model
}

#[test]
fn a_rename_reaches_the_page_with_both_names() {
    let model = model_with_report();
    let rows = model.rows();

    assert_eq!(model.basis(), "newest");
    assert_eq!(rows[0]["option"], "a.old");
    assert_eq!(rows[0]["to"], "a.new");
    assert_eq!(rows[0]["kind"], "renamed");
}

#[test]
fn a_report_belongs_to_one_host() {
    let mut model = model_with_report();

    model.handle(shown("alpha"));
    assert_eq!(model.basis(), "newest");

    model.handle(shown("beta"));
    assert_eq!(model.basis(), "");
}

#[test]
fn a_cancelled_check_is_no_error() {
    let mut model = UpgradeModel::default();

    model.handle(UpgradeMsg::Checked(Err(PreviewError::Cancelled)));
    assert_eq!(model.error(), "");

    model.handle(UpgradeMsg::Checked(Err(PreviewError::NotLocal)));
    assert_ne!(model.error(), "");
}
