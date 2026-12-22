use super::*;

#[test]
fn timeouts_come_before_the_default_configs() {
    let text = ssh_config(Duration::from_secs(10), None);

    let lines: Vec<&str> = text.lines().skip(1).collect();

    assert_eq!(
        lines,
        [
            "ConnectTimeout 10",
            "ServerAliveInterval 5",
            "ServerAliveCountMax 2",
            "Include ~/.ssh/config",
            "Include /etc/ssh/ssh_config",
        ]
    );
}

#[test]
fn a_user_config_replaces_the_defaults() {
    let text = ssh_config(
        Duration::from_secs(3),
        Some(Path::new("/home/user/my ssh/config")),
    );

    assert!(text.contains("ConnectTimeout 3\n"));
    assert!(text.ends_with("Include \"/home/user/my ssh/config\"\n"));
    assert!(!text.contains("/etc/ssh/ssh_config"));
}

#[test]
fn a_user_config_that_cannot_be_quoted_is_left_out() {
    let text = ssh_config(
        Duration::from_secs(3),
        Some(Path::new("/tmp/x\"\nProxyCommand id")),
    );

    assert!(!text.contains("ProxyCommand"));
    assert!(text.contains("Include ~/.ssh/config"));
}

#[test]
fn a_zero_timeout_still_times_out() {
    assert!(ssh_config(Duration::ZERO, None).contains("ConnectTimeout 1\n"));
}

#[test]
fn config_path_must_not_contain_spaces() {
    assert!(usable_config_path(Path::new(
        "/run/user/1000/drakeflake/fleet-ssh.conf"
    )));
    assert!(!usable_config_path(Path::new("/tmp/my dir/fleet-ssh.conf")));
    assert!(!usable_config_path(Path::new("")));
}
