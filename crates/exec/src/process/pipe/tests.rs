use core::time::Duration;
use std::io::Write as _;

use super::*;

fn collect(reader: std::io::PipeReader, grace: Duration) -> (bool, String) {
    let mut collector = read_pipe(Some(reader), usize::MAX, None);
    let closed = collector.closed_by(Instant::now() + grace);

    (closed, decode(collector.take("test", "stdout").unwrap()).0)
}

#[test]
fn a_pipe_that_closes_returns_everything() {
    let (reader, mut writer) = std::io::pipe().unwrap();
    writer.write_all("gr\u{fc}n".as_bytes()).unwrap();
    drop(writer);

    assert_eq!(
        collect(reader, Duration::from_secs(5)),
        (true, "gr\u{fc}n".to_owned())
    );
}

#[test]
fn a_pipe_held_open_keeps_what_was_read() {
    let (reader, mut writer) = std::io::pipe().unwrap();
    writer.write_all(b"partial").unwrap();

    let started = Instant::now();
    let (closed, output) = collect(reader, Duration::from_millis(300));

    assert!(!closed);
    assert_eq!(output, "partial");
    assert!(started.elapsed() < Duration::from_secs(2));
    drop(writer);
}

#[test]
fn a_closed_pipe_stays_closed() {
    let (reader, writer) = std::io::pipe().unwrap();
    drop(writer);

    let mut collector = read_pipe(Some(reader), usize::MAX, None);
    let deadline = Instant::now() + Duration::from_secs(5);

    assert!(collector.closed_by(deadline));
    assert!(collector.closed_by(deadline));
}

#[test]
fn invalid_utf8_is_replaced() {
    let (reader, mut writer) = std::io::pipe().unwrap();
    writer.write_all(&[b'a', 0xff, b'b']).unwrap();
    drop(writer);

    assert_eq!(collect(reader, Duration::from_secs(5)).1, "a\u{fffd}b");
}

#[test]
fn the_original_bytes_are_kept_only_when_they_are_not_utf8() {
    assert_eq!(
        decode(vec![b'a', 0xff]),
        ("a\u{fffd}".to_owned(), Some(vec![b'a', 0xff]))
    );
    assert_eq!(decode(b"ab".to_vec()), ("ab".to_owned(), None));
}

#[test]
fn output_past_the_limit_is_drained_and_reported() {
    let (reader, mut writer) = std::io::pipe().unwrap();
    let mut collector = read_pipe(Some(reader), 4, None);

    writer.write_all(b"abc").unwrap();
    writer.write_all(b"defgh").unwrap();
    drop(writer);

    assert!(collector.closed_by(Instant::now() + Duration::from_secs(5)));
    assert_eq!(collector.take("test", "stdout"), Err(Overflowed));
}
