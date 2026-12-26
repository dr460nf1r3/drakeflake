mod activation;
mod build;
mod evaluation;
mod packages;

use std::collections::BTreeSet;
use std::path::Path;

use super::*;

/// What Nix 2.35.6, Lix 2.95.4 and nh 4.5.2 wrote for one mistake each, with the path of the flake
/// changed.
fn recorded(name: &str) -> String {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tests/recorded");
    std::fs::read_to_string(folder.join(name)).unwrap()
}

fn cause_of(name: &str) -> Cause {
    explain(&recorded(name)).unwrap()
}

/// The name of the file without the folder, which is another one in each recording.
fn at(place: Option<&Place>) -> (&str, usize) {
    let place = place.unwrap();
    (place.file.rsplit('/').next().unwrap(), place.line)
}

fn names(files: &[String]) -> Vec<&str> {
    files
        .iter()
        .map(|file| file.rsplit('/').next().unwrap())
        .collect()
}

fn assert_unknown(output: &str) {
    assert_eq!(explain(output).unwrap().key(), "unknown", "{output}");
}

#[test]
fn an_unknown_message_keeps_its_lines_and_drops_the_trace() {
    for name in ["unknownerr.cppnix", "unknownerr.lix"] {
        assert_eq!(
            cause_of(name),
            Cause::Unknown {
                lines: vec!["<b>boom</b> from my file".to_owned()]
            }
        );
    }
}

#[test]
fn an_unknown_message_is_cut() {
    let long = "x".repeat(2 * UNKNOWN_LINE_CHARS);
    let output = format!("error: {long}\n{}", "       more\n".repeat(50));

    let Some(Cause::Unknown { lines }) = explain(&output) else {
        panic!("{output}");
    };

    assert_eq!(lines.len(), UNKNOWN_LINES);
    assert_eq!(lines[0].len(), UNKNOWN_LINE_CHARS);
    assert_eq!(lines[1], "more");
}

#[test]
fn output_without_an_error_has_no_cause() {
    for output in [
        "",
        "building the system configuration...",
        "Error: no such host",
    ] {
        assert_eq!(explain(output), None);
    }
}

#[test]
fn only_what_a_terminal_still_shows_is_read() {
    assert_eq!(
        clean_line("50%\r\u{1b}[K\u{1b}[31;1merror:\u{1b}[0m boom\r"),
        "error: boom"
    );
    assert_eq!(
        clean_line("\u{1b}]0;title\u{7}a\u{1b}]8;;x\u{1b}\\b\u{8}"),
        "ab"
    );
}

#[test]
fn a_trace_gives_every_position() {
    let found = places(&recorded("recursion.trace"));
    let own: BTreeSet<_> = found
        .iter()
        .filter(|place| place.file.ends_with("/recursion.nix"))
        .map(|place| place.line)
        .collect();

    assert!(found.len() > own.len());
    assert_eq!(own, BTreeSet::from([3]));
}

#[test]
fn every_key_has_a_recording() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tests/recorded");

    let found: BTreeSet<_> = std::fs::read_dir(folder)
        .unwrap()
        .filter_map(|entry| explain(&std::fs::read_to_string(entry.unwrap().path()).unwrap()))
        .map(|cause| cause.key())
        .collect();

    let keys = BTreeSet::from(Cause::KEYS);
    assert_eq!(keys.difference(&found).collect::<Vec<_>>(), [&""; 0]);
}
