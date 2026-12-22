use std::ffi::OsString;
use std::path::Path;

use drakeflake_fleet::Node;

use super::*;
use crate::hub::terminal::terminal_command;

fn node(host: Option<&str>) -> Node {
    Node {
        name: "beta".to_owned(),
        target_host: host.map(str::to_owned),
        target_user: Some("deploy".to_owned()),
        target_port: Some(2222),
        ..Node::default()
    }
}

#[test]
fn the_script_logs_in_with_the_hive_values() {
    let script = node_terminal_script(
        &node(Some("192.0.2.12")),
        Some("alpha"),
        Some(Path::new("/home/user/ssh config")),
    )
    .unwrap();

    assert!(
        script.starts_with(
            "'ssh' '-F' '/home/user/ssh config' '-l' 'deploy' '-p' '2222' '--' '192.0.2.12'; status=$?;"
        ),
        "{script}"
    );
}

#[test]
fn this_machine_and_a_local_node_get_no_terminal() {
    assert_eq!(
        node_terminal_script(&node(Some("192.0.2.12")), Some("beta"), None),
        Err(NoTerminal::ThisMachine)
    );
    assert_eq!(
        node_terminal_script(&node(None), None, None),
        Err(NoTerminal::LocalOnly)
    );
    assert_eq!(
        node_terminal_script(&node(Some("-oProxyCommand=x")), None, None),
        Err(NoTerminal::UnsafeTarget)
    );
}

/// The self-test's stub stands in for the terminal, so no test starts a real one.
#[test]
fn a_chosen_terminal_gets_the_script_as_one_word() {
    let command =
        terminal_command("'ssh' '--' 'beta'", Some(OsString::from("/stub/terminal"))).unwrap();

    assert_eq!(
        command,
        ["/stub/terminal", "sh", "-c", "'ssh' '--' 'beta'"].map(OsString::from)
    );
}
