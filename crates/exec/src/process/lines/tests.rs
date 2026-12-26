use std::sync::{Arc, Mutex};

use super::*;

fn recorder() -> (LineSink, Arc<Mutex<Vec<String>>>) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let shared = Arc::clone(&seen);
    let sink = LineSink::new(move |line| shared.lock().unwrap().push(line.to_owned()));

    (sink, seen)
}

#[test]
fn lines_split_across_chunks_arrive_whole() {
    let (sink, seen) = recorder();
    let mut lines = Lines::new(sink);

    lines.feed(b"building '/nix/store/a");
    lines.feed(b"bc.drv'\r\ncopying");
    lines.feed(b" path\n");

    assert_eq!(
        *seen.lock().unwrap(),
        ["building '/nix/store/abc.drv'", "copying path"]
    );
}

#[test]
fn a_character_split_between_chunks_stays_one_character() {
    let (sink, seen) = recorder();
    let mut lines = Lines::new(sink);
    let word = "gr\u{fc}n\n".as_bytes();

    lines.feed(word.get(..3).unwrap());
    lines.feed(word.get(3..).unwrap());

    assert_eq!(*seen.lock().unwrap(), ["gr\u{fc}n"]);
}

#[test]
fn the_last_line_without_a_newline_arrives_at_the_end() {
    let (sink, seen) = recorder();
    let mut lines = Lines::new(sink);

    lines.feed(b"error: no system");
    assert!(seen.lock().unwrap().is_empty());

    lines.finish();
    lines.finish();

    assert_eq!(*seen.lock().unwrap(), ["error: no system"]);
}

/// The program decides how long a line gets, so the rest of an endless one is dropped.
#[test]
fn a_line_without_an_end_is_cut() {
    let (sink, seen) = recorder();
    let mut lines = Lines::new(sink);

    for _ in 0_i32..100_i32 {
        lines.feed(&[b'x'; 16 * 1024]);
    }

    assert_eq!(lines.pending.len(), MAX_LINE);

    lines.feed(b"tail\nnext\n");

    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[0].len(), MAX_LINE);
    assert_eq!(seen[1], "next");
}

#[test]
fn an_error_behind_a_long_progress_line_arrives() {
    let (sink, seen) = recorder();
    let mut lines = Lines::new(sink);

    for _ in 0_i32..100_i32 {
        lines.feed(&[b'x'; 1024]);
        lines.feed(b"\r");
    }

    lines.feed(b"error: boom\r\n");

    assert!(seen.lock().unwrap()[0].ends_with("\rerror: boom"));
}

#[test]
fn tokens_in_urls_never_reach_the_sink() {
    let (sink, seen) = recorder();
    let mut lines = Lines::new(sink);

    lines.feed(b"fetching https://user:secret@example.org/x?access_token=abc\n");

    assert_eq!(
        *seen.lock().unwrap(),
        ["fetching https://***@example.org/x?access_token=***"]
    );
}
