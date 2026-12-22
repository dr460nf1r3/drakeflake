use std::sync::{Arc, Mutex};

use super::super::*;
use crate::hub::Hub;
use crate::hub::argv::arg;

#[test]
fn every_line_of_a_program_reaches_the_tap_while_the_screen_shows_it() {
    let hub = Arc::new(Hub::default());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let shared = Arc::clone(&seen);

    let outcome = Exclusive::detached(&hub).stream_pty_lines(
        OsStr::new("sh"),
        &[
            arg("-c"),
            arg("echo 'alpha | Building alpha' >&2; printf 'alpha | Activation successful'"),
        ],
        Path::new("/"),
        LineSink::new(move |line| shared.lock().unwrap().push(line.to_owned())),
    );

    assert_eq!(outcome, Outcome::Succeeded);
    assert_eq!(
        *seen.lock().unwrap(),
        ["alpha | Building alpha", "alpha | Activation successful"]
    );
}
