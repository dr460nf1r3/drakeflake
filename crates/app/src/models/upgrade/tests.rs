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
    model_checked_with(Basis::Newest)
}

fn model_checked_with(basis: Basis) -> UpgradeModel {
    let mut model = UpgradeModel::default();
    model.handle(shown("alpha"));
    model.handle(UpgradeMsg::Checked(Ok(UpgradeReport {
        basis,
        new_options: NewOptions::Found(vec![Addition {
            name: "programs.git.lfs.enable".into(),
            summary: "Large files".to_owned(),
            type_name: "boolean".to_owned(),
            reason: Reason::InUse("programs.git".to_owned()),
            more: 2,
        }]),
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

#[test]
fn a_new_option_comes_with_its_reason() {
    let model = model_with_report();
    let options = model.new_options();

    assert_eq!(model.new_options_state(), "found");
    assert_eq!(options[0]["option"], "programs.git.lfs.enable");
    assert_eq!(options[0]["reason"], "used");
    assert_eq!(options[0]["by"], "programs.git");
    assert_eq!(options[0]["more"], 2_u8);
}

#[test]
fn a_failed_look_for_new_options_keeps_the_rest_of_the_report() {
    let mut model = UpgradeModel::default();
    model.handle(UpgradeMsg::Checked(Ok(UpgradeReport {
        basis: Basis::Newest,
        new_options: NewOptions::Failed("no network".to_owned()),
        notices: Vec::new(),
    })));

    assert_eq!(model.new_options_state(), "failed");
    assert_eq!(model.new_options_error(), "no network");
    assert_eq!(model.error(), "");
    assert_eq!(model.basis(), "newest");
}

#[test]
fn another_target_drops_the_report() {
    let mut model = model_with_report();
    model.running = Some(CancelToken::new());

    model.handle(UpgradeMsg::Reset);

    assert_eq!((model.basis(), model.next_release()), Default::default());
    assert!(!model.checking());
}

#[test]
fn changed_files_start_a_check_only_for_the_inputs_in_use() {
    let mut current = model_checked_with(Basis::Current);
    current.handle(UpgradeMsg::Outdated);
    assert!(current.running.is_some());

    let mut newest = model_with_report();
    newest.handle(UpgradeMsg::Outdated);
    assert!(newest.running.is_none());
}
