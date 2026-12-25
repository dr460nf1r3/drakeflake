use std::sync::mpsc;

use super::*;
use crate::Section;

const QUICK: Duration = Duration::from_millis(50);

fn window(dir: &Path) -> (Option<Listener>, mpsc::Receiver<OpenRequest>) {
    let (sender, receiver) = mpsc::channel();
    let listener = listen_in(dir, QUICK, move |request| {
        sender.send(request).unwrap();
    });

    (listener.unwrap(), receiver)
}

fn raw(dir: &Path, message: &[u8]) -> Vec<u8> {
    let mut stream = UnixStream::connect(dir.join(SOCKET)).unwrap();
    stream.write_all(message).unwrap();
    stream.shutdown(Shutdown::Write).unwrap();

    let mut answer = Vec::new();

    // A refused message may be left unread, which resets the connection.
    stream.read_to_end(&mut answer).ok();
    answer
}

#[test]
fn the_open_window_gets_the_request() {
    let dir = tempfile::tempdir().unwrap();
    let (listener, requests) = window(dir.path());
    let request = OpenRequest {
        section: Some(Section::Fleet),
        target: Some("Servers".to_owned()),
        token: Some("token".to_owned()),
        ..OpenRequest::default()
    };

    send_in(dir.path(), &request).unwrap();
    assert_eq!(requests.try_recv(), Ok(request));

    let mode = std::fs::metadata(dir.path().join(SOCKET))
        .unwrap()
        .permissions()
        .mode();

    assert_eq!(mode & 0o777, OWNER_ONLY);

    drop(listener);
    assert!(matches!(
        send_in(dir.path(), &OpenRequest::default()),
        Err(SendError::NoWindow(_))
    ));
}

#[test]
fn bad_messages_are_refused_and_the_next_one_is_read() {
    let dir = tempfile::tempdir().unwrap();
    let (_listener, requests) = window(dir.path());
    let long = format!(r#"{{"target":"{}"}}"#, "x".repeat(5000));

    for message in [
        b"{\"section\":\"nowhere\"}".as_slice(),
        b"\xff",
        b"",
        long.as_bytes(),
    ] {
        assert_eq!(raw(dir.path(), message), b"");
    }

    let silent = UnixStream::connect(dir.path().join(SOCKET)).unwrap();

    send_in(dir.path(), &Section::Inputs.into()).unwrap();
    assert_eq!(
        requests.try_iter().collect::<Vec<_>>(),
        [OpenRequest::from(Section::Inputs)]
    );

    drop(silent);
}

#[test]
fn a_failed_connection_waits_and_leaves_the_loop_running() {
    let started = std::time::Instant::now();

    serve(Err(io::Error::other("too many open files")), QUICK, &|_| {});

    assert!(started.elapsed() >= QUICK);
}

#[test]
fn only_the_first_window_listens() {
    let dir = tempfile::tempdir().unwrap();
    let (first, requests) = window(dir.path());

    assert!(window(dir.path()).0.is_none());
    send_in(dir.path(), &OpenRequest::default()).unwrap();
    requests.try_recv().unwrap();

    drop(first);
    assert!(window(dir.path()).0.is_some());
}

#[test]
fn a_socket_left_by_a_crash_is_replaced() {
    let dir = tempfile::tempdir().unwrap();
    drop(UnixListener::bind(dir.path().join(SOCKET)).unwrap());
    send_in(dir.path(), &OpenRequest::default()).unwrap_err();

    let (_listener, requests) = window(dir.path());
    send_in(dir.path(), &OpenRequest::default()).unwrap();
    requests.try_recv().unwrap();
}

#[test]
fn a_refusal_is_not_a_missing_window() {
    let dir = tempfile::tempdir().unwrap();
    let socket = UnixListener::bind(dir.path().join(SOCKET)).unwrap();

    let older = thread::spawn(move || {
        let (mut stream, _) = socket.accept().unwrap();
        stream.read_to_end(&mut Vec::new()).unwrap();
    });

    assert!(matches!(
        send_in(dir.path(), &OpenRequest::default()),
        Err(SendError::Refused)
    ));
    older.join().unwrap();
}
