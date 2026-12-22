use regex::Regex;

#[expect(
    clippy::expect_used,
    reason = "patterns are constants exercised by the tests"
)]
pub fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("valid pattern")
}
