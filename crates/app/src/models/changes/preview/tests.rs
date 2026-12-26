use drakeflake_plan::STATE_PREFIX;

use super::readable;

#[test]
fn the_state_line_does_not_hide_the_settings() {
    let state = "x".repeat(4_000);
    let text = format!("# GENERATED\n{STATE_PREFIX}{state}\n{{\n  a = 1;\n}}\n");

    assert_eq!(
        readable(&text),
        format!("# GENERATED\n{STATE_PREFIX}…\n{{\n  a = 1;\n}}")
    );
}
