use super::*;

/// The texts are those of `switch-to-configuration` in nixpkgs, which a test cannot run.
#[test]
fn units_that_failed_are_named() {
    for (output, units, scope) in [
        (
            "activating the configuration...\nwarning: the following units failed: a.service, b.service\n\n× a.service - A\nerror: running switch-to-configuration failed\n",
            vec!["a.service", "b.service"],
            UnitScope::System,
        ),
        (
            "warning: the following user units failed: c.service\nSee `systemctl --user status c.service`\n",
            vec!["c.service"],
            UnitScope::User,
        ),
    ] {
        assert_eq!(
            explain(output),
            Some(Cause::UnitsFailed {
                units: units.iter().map(|unit| (*unit).to_owned()).collect(),
                scope,
            })
        );
    }

    assert_eq!(
        explain("the following new units were started: a.service"),
        None
    );
}
