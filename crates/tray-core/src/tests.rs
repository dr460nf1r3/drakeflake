use std::os::unix::ffi::OsStrExt as _;

use super::*;

pub fn update(name: &str, link: Option<&str>) -> InputUpdate {
    InputUpdate {
        name: name.to_owned(),
        locked_at: None,
        link: link.map(str::to_owned),
    }
}

#[test]
fn check_once_exits_non_zero_only_on_errors() {
    assert_eq!(
        check_once_result(Ok(Vec::new())),
        (0_i32, "up to date".to_owned())
    );
    assert_eq!(
        check_once_result(Ok(vec![update("nixpkgs", None), update("nur", None)])),
        (0_i32, "updates available: nixpkgs, nur".to_owned())
    );
    assert_eq!(
        check_once_result(Err(CheckError::NotLocal)),
        (
            1_i32,
            "error: the configured flake is not a local directory".to_owned()
        )
    );
}

#[test]
fn a_one_off_check_logs_to_its_own_file() {
    let tray = Mode::from_arg(None);
    let once = Mode::from_arg(Some(OsStr::new("--check-once")));

    assert_eq!(Mode::from_arg(Some(OsStr::from_bytes(b"\xff"))), Mode::Tray);

    assert_eq!(tray, Mode::Tray);
    assert_eq!(once, Mode::CheckOnce);
    assert_eq!(tray.log_name("drakeflake-tray"), "drakeflake-tray");
    assert_eq!(once.log_name("drakeflake-tray"), "drakeflake-tray-check");
}
