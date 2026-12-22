use std::path::Path;

use super::*;

fn node(host: Option<&str>, user: Option<&str>, port: Option<u16>) -> Node {
    Node {
        name: "alpha".to_owned(),
        target_host: host.map(str::to_owned),
        target_user: user.map(str::to_owned),
        target_port: port,
        ..Node::default()
    }
}

#[test]
fn a_full_target_becomes_flags_before_the_host() {
    let target =
        SshTarget::try_from(&node(Some("192.0.2.12"), Some("deploy"), Some(2222))).unwrap();

    assert_eq!(
        target.ssh_args(Some(Path::new("/home/user/my ssh.conf"))),
        [
            "ssh",
            "-F",
            "/home/user/my ssh.conf",
            "-l",
            "deploy",
            "-p",
            "2222",
            "--",
            "192.0.2.12"
        ]
    );
}

#[test]
fn unset_parts_leave_their_flags_out() {
    let target = SshTarget::try_from(&node(Some("alpha.example"), None, None)).unwrap();

    assert_eq!(target.ssh_args(None), ["ssh", "--", "alpha.example"]);
}

#[test]
fn an_ipv6_host_reaches_ssh_without_its_brackets() {
    for host in ["2001:db8::1", "[2001:db8::1]"] {
        assert_eq!(
            SshTarget::try_from(&node(Some(host), None, None)).map(|target| target.ssh_args(None)),
            Ok(["ssh", "--", "2001:db8::1"].map(str::to_owned).to_vec())
        );
    }
}

#[test]
fn hive_text_that_could_read_as_an_option_is_refused() {
    let refused = [
        node(None, None, None),
        node(Some(""), None, None),
        node(Some("-oProxyCommand=touch"), None, None),
        node(Some("alpha beta"), None, None),
        node(Some("alpha;reboot"), None, None),
        node(Some("alpha"), Some("-oProxyCommand=x"), None),
        node(Some("alpha"), Some("Root"), None),
        node(Some("alpha"), Some("9user"), None),
        node(Some("alpha"), Some(""), None),
        node(Some("alpha"), None, Some(0)),
    ];

    for each in refused {
        assert_eq!(SshTarget::try_from(&each), Err(Refused), "{each:?}");
    }
}
