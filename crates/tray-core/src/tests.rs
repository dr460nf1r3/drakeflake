use std::ffi::OsString;
use std::os::unix::ffi::OsStrExt as _;

use super::*;
use crate::error::CheckError;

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
        OneOff {
            code: 0_i32,
            lines: vec!["up to date".to_owned()]
        }
    );
    assert_eq!(
        check_once_result(Ok(vec![update("nixpkgs", None), update("nur", None)])),
        OneOff {
            code: 0_i32,
            lines: vec!["updates available: nixpkgs, nur".to_owned()]
        }
    );
    assert_eq!(
        check_once_result(Err(CheckError::NotLocal)),
        OneOff {
            code: 1_i32,
            lines: vec!["error: the configured flake is not a local directory".to_owned()]
        }
    );
}

#[test]
fn only_the_check_flag_starts_a_one_off_check() {
    assert_eq!(Mode::from_arg(None), Mode::Tray);
    assert_eq!(
        Mode::from_arg(Some(OsStr::new("--check-once"))),
        Mode::CheckOnce
    );
    assert_eq!(Mode::from_arg(Some(OsStr::from_bytes(b"\xff"))), Mode::Tray);
}

#[test]
fn a_one_off_check_logs_to_its_own_file() {
    assert_eq!(Mode::Tray.log_name("drakeflake-tray"), "drakeflake-tray");
    assert_eq!(
        Mode::CheckOnce.log_name("drakeflake-tray"),
        "drakeflake-tray-check"
    );
}

#[test]
fn a_shown_lock_error_is_not_its_own_cause() {
    let error = CheckError::Lock(drakeflake_flake::LockError::NoNodes);

    assert!(core::error::Error::source(&error).is_none());
}

#[test]
fn only_the_check_flag_is_a_known_argument() {
    let args = ["--check-once", "--check-onc", "--help"].map(OsString::from);

    assert_eq!(
        unknown_args(&args).collect::<Vec<_>>(),
        ["--check-onc", "--help"]
    );
    assert_eq!(unknown_args(&[]).count(), 0);
}

#[test]
fn a_fleet_that_cannot_be_checked_fails_the_one_off_check() {
    let mut once = check_once_result(Ok(Vec::new()));
    let state = FleetState::default().after(fleet::Round::from([(
        "/srv/infra".to_owned(),
        Err(drakeflake_evaluate::FleetProblem::Missing),
    )]));

    fleet_once_lines(&mut once, &state);

    assert_eq!(once.code, 1_i32);
    assert_eq!(once.lines[0], "up to date");
    assert!(once.lines[1].starts_with("fleet infra: error: colmena is not installed"));

    let mut quiet = check_once_result(Ok(Vec::new()));
    fleet_once_lines(&mut quiet, &FleetState::default());

    assert_eq!(quiet.code, 0_i32);
    assert_eq!(quiet.lines.len(), 1);
}
