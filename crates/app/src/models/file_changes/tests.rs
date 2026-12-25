use super::*;

#[test]
fn a_long_diff_is_cut() {
    let change = FileChange {
        file: "a.nix".to_owned(),
        before: String::new(),
        after: String::new(),
        diff: "+line\n".repeat(DIFF_LINES + 5),
    };

    let row = change_row(&change);
    assert_eq!(row["more"], 5_i32);
    assert_eq!(row["diff"].as_str().unwrap().lines().count(), DIFF_LINES);
}
