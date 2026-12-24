use super::*;

#[test]
fn one_line_shortens_on_char_boundaries() {
    assert_eq!(one_line("a\n  b", 10), "a b");
    assert_eq!(one_line("äöüäöü", 4), "äöü…");
    assert_eq!(one_line("", 3), "");
    assert_eq!(one_line("abc", 0), "…");
}

#[test]
fn counts_saturate() {
    assert_eq!(count_i32(usize::MAX), i32::MAX);
    assert_eq!(count_i32(3), 3_i32);
}

#[test]
fn an_empty_folder_is_not_opened() {
    assert!(matches!(
        open_folder(Path::new("")),
        Err(OpenFolderError::NoFolder)
    ));
}

#[test]
fn the_opener_gets_only_an_absolute_folder() {
    let [_, folder] = opener_command(Path::new("-images"));
    assert!(Path::new(&folder).is_absolute(), "{folder:?}");
    assert!(Path::new(&folder).ends_with("-images"));

    let [_, unchanged] = opener_command(Path::new("/tmp/logs"));
    assert_eq!(unchanged, "/tmp/logs");
}

#[test]
fn one_line_never_exceeds_its_limit() {
    let mut seed = 3_u64;
    let mut pick = |below: usize| test_rng::pick(&mut seed, below);

    for _ in 0_u32..500_u32 {
        let len = pick(30);
        let text: String = core::iter::repeat_with(|| ['a', 'ä', ' ', '\n', '\t', '…'][pick(6)])
            .take(len)
            .collect();

        let max = pick(12) + 1;
        let line = one_line(&text, max);

        assert!(line.chars().count() <= max, "{text:?} at {max}: {line:?}");
        assert!(!line.contains(['\n', '\t']), "{text:?}: {line:?}");
    }
}
