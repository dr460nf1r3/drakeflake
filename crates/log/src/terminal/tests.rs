use super::*;

#[test]
fn only_a_terminal_gets_colour() {
    assert!(!wants_color(false));
}
