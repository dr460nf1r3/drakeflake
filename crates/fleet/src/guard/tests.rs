use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::process::{Command, Output};

use super::*;

/// A node made of folders. `systemd-run` starts its command in the background, `nix-env` and the
/// two systems write down that they ran.
struct Node {
    root: PathBuf,
}

impl Node {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("drakeflake-{name}-{}", std::process::id()));
        let node = Self { root };

        for system in ["old", "new"] {
            node.program(
                &format!("{system}/bin/switch-to-configuration"),
                &format!("echo \"{system} $1\" >>\"{}/ran\"", node.root.display()),
            );
        }

        node.program(
            "bin/systemd-run",
            "while [ \"$1\" != /bin/sh ]; do shift; done\n\"$@\" >/dev/null 2>&1 &",
        );
        node.program("bin/systemctl", "exit 1");
        node.program(
            "bin/nix-env",
            &format!("echo profile >>\"{}/ran\"", node.root.display()),
        );
        node.program(
            "bin/readlink",
            &format!("echo \"{}/old\"", node.root.display()),
        );

        node
    }

    fn program(&self, path: &str, body: &str) {
        let path = self.root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn step(&self, words: [&str; 3]) -> Output {
        let script = GUARD_SCRIPT.replace(
            "/run/drakeflake-guard",
            &self.root.join("guard").display().to_string(),
        );

        let path = format!(
            "{}:{}",
            self.root.join("bin").display(),
            std::env::var("PATH").unwrap()
        );

        Command::new("sh")
            .args(["-c", &script, "drakeflake"])
            .args(words)
            .env("PATH", path)
            .output()
            .unwrap()
    }

    fn start(&self, seconds: &str) {
        let system = format!("/nix/store/../..{}/new", self.root.display());
        let started = self.step(["start", &system, seconds]);
        assert!(started.status.success(), "{started:?}");
    }

    fn ran(&self) -> Vec<String> {
        std::fs::read_to_string(self.root.join("ran"))
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect()
    }
}

impl Drop for Node {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.root).ok();
    }
}

#[test]
fn a_kept_system_becomes_the_boot_default_only_after_the_answer() {
    let node = Node::new("guard-keep");
    node.start("60");

    assert!(node.step(["await", "", "20"]).status.success());
    assert_eq!(node.ran(), ["new test"]);

    assert!(node.step(["keep", "", ""]).status.success());
    assert!(node.step(["keep", "", ""]).status.success());
    assert_eq!(node.ran(), ["new test", "profile", "new boot"]);
}

#[test]
fn without_an_answer_the_previous_system_comes_back_and_a_late_one_is_refused() {
    let node = Node::new("guard-late");
    node.start("0");

    assert!(node.step(["back", "", "20"]).status.success());
    let late = node.step(["keep", "", ""]);

    assert!(!late.status.success());
    assert!(String::from_utf8_lossy(&late.stdout).contains("already went back"));
    assert_eq!(node.ran(), ["new test", "old test"]);
}

#[test]
fn an_unhealthy_node_goes_back_before_its_time_is_over() {
    let node = Node::new("guard-back");
    node.start("600");

    assert!(node.step(["back", "", "20"]).status.success());
    assert_eq!(node.ran(), ["new test", "old test"]);
}

#[test]
fn a_boot_loader_that_fails_is_told_with_its_output() {
    let node = Node::new("guard-boot");
    node.program("bin/nix-env", "echo no space left on device\nexit 1");
    node.start("60");

    let kept = node.step(["keep", "", ""]);

    assert!(!kept.status.success());
    assert_eq!(
        String::from_utf8_lossy(&kept.stdout).trim(),
        "no space left on device"
    );
}

/// The health check decides whether the system stays, so the exit code is only told.
#[test]
fn an_activation_that_fails_says_so() {
    let node = Node::new("guard-activation");
    node.program(
        "new/bin/switch-to-configuration",
        "echo snippet failed\nexit 2",
    );
    node.start("60");

    let awaited = node.step(["await", "", "20"]);

    assert!(awaited.status.success());
    assert_eq!(
        String::from_utf8_lossy(&awaited.stdout),
        "snippet failed\nDrakeFlake: the activation ended with exit code 2\n"
    );
}

#[test]
fn a_system_that_is_not_on_the_node_starts_nothing() {
    let node = Node::new("guard-missing");
    let refused = node.step([
        "start",
        "/nix/store/00000000000000000000000000000000-gone",
        "60",
    ]);

    assert!(!refused.status.success());
    assert!(!node.root.join("guard").exists());
}

#[test]
fn only_the_end_line_of_colmena_counts_as_done() {
    let done = "alpha | DrakeFlake: the new system stays\nalpha | Succeeded\nbeta | Succeeded";
    let cut = "alpha | DrakeFlake: the new system stays";
    let failed = "alpha | DrakeFlake: the node already went back to its previous system\nalpha | Failed: Child process exited with error code: 1";

    assert_eq!(
        answer_of("alpha", done),
        GuardAnswer::Done(vec!["DrakeFlake: the new system stays".to_owned()])
    );
    assert!(matches!(answer_of("alpha", cut), GuardAnswer::Refused(_)));
    assert_eq!(
        answer_of("alpha", failed),
        GuardAnswer::Refused(Some(
            "DrakeFlake: the node already went back to its previous system".to_owned()
        ))
    );
}
