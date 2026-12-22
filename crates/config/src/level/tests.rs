use super::*;
use crate::Config;

#[test]
fn levels_parse_with_the_warning_alias() {
    assert_eq!(parse_log_level("Debug"), Some(LevelFilter::Debug));
    assert_eq!(parse_log_level("warning"), Some(LevelFilter::Warn));
    assert_eq!(parse_log_level("loud"), None);
    assert_eq!(parse_log_level(" OFF\n"), Some(LevelFilter::Off));
    assert_eq!(parse_log_level(""), None);

    for level in LevelFilter::iter() {
        assert_eq!(parse_log_level(&log_level_name(level)), Some(level));
    }
}

#[test]
fn the_file_keeps_lowercase_names_and_an_unknown_one_falls_back() {
    let read = |text: &str| toml::from_str::<Config>(text).unwrap().general.log_level;

    assert_eq!(
        read("[general]\nlog_level = \"warning\"\n"),
        LevelFilter::Warn
    );
    assert_eq!(read("[general]\nlog_level = \"loud\"\n"), LevelFilter::Info);
    assert_eq!(read(""), LevelFilter::Info);

    let mut config = Config::default();
    config.general.log_level = LevelFilter::Trace;

    let text = toml::to_string(&config).unwrap();
    assert!(text.contains("log_level = \"trace\""), "{text}");
}
