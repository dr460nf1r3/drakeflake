use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt as _;

use super::{PROBE_ARG, probe_requested};

fn not_utf8() -> OsString {
    OsString::from_vec(vec![b'x', 0xff, b'y'])
}

#[test]
fn the_probe_argument_starts_the_probe() {
    assert!(probe_requested([
        OsString::from("drakeflake"),
        OsString::from(PROBE_ARG)
    ]));
    assert!(probe_requested([not_utf8(), OsString::from(PROBE_ARG)]));
}

#[test]
fn other_arguments_start_the_app() {
    assert!(!probe_requested([OsString::from("drakeflake")]));
    assert!(!probe_requested([OsString::from("drakeflake"), not_utf8()]));
    assert!(!probe_requested([OsString::from(PROBE_ARG)]));
}
