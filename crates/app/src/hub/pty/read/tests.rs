use std::os::fd::OwnedFd;
use std::time::Instant;

use super::*;

#[test]
fn a_stopped_reader_ends_while_the_writer_stays_open() {
    let (reader, writer) = std::io::pipe().unwrap();
    let (sender, receiver) = mpsc::sync_channel(1);

    let stop = read_output(File::from(OwnedFd::from(reader)), sender);
    stop.store(true, Ordering::Relaxed);
    let started = Instant::now();

    assert_eq!(
        receiver.recv_timeout(Duration::from_secs(5)),
        Err(mpsc::RecvTimeoutError::Disconnected)
    );
    assert!(started.elapsed() < Duration::from_secs(2));
    drop(writer);
}

#[test]
fn output_is_passed_on_as_it_arrives() {
    let (reader, mut writer) = std::io::pipe().unwrap();
    let (sender, receiver) = mpsc::sync_channel(1);
    let stop = read_output(File::from(OwnedFd::from(reader)), sender);

    std::io::Write::write_all(&mut writer, b"first").unwrap();

    assert_eq!(
        receiver.recv_timeout(Duration::from_secs(5)).unwrap(),
        b"first"
    );
    stop.store(true, Ordering::Relaxed);
}
