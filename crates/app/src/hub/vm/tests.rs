use std::os::unix::fs::PermissionsExt as _;

use super::*;
use crate::hub::test_support::{console_lines, hub_with};

const SCRIPT: &str = "exec qemu-kvm -cpu max \\\n    -name alpha \\\n    -m 1024 \\\n    -smp 1 \\\n    $QEMU_OPTS \\\n";

fn start(text: &str) -> Start {
    start_for(
        Path::new("/vm/bin/run-alpha-vm"),
        text,
        Path::new("/cache/vm/alpha.qcow2"),
    )
}

#[test]
fn the_defaults_of_nixpkgs_get_more_memory_and_cores() {
    assert_eq!(
        start(SCRIPT),
        Start {
            command: [
                "env",
                "NIX_DISK_IMAGE=/cache/vm/alpha.qcow2",
                "QEMU_OPTS=-m 4096 -smp 2",
                "/vm/bin/run-alpha-vm"
            ]
            .map(OsString::from)
            .to_vec(),
            in_terminal: false,
        }
    );
}

#[test]
fn memory_shared_with_virtiofs_grows_with_the_machine() {
    let start = start(&format!(
        "{SCRIPT}    -object memory-backend-memfd,id=mem0,size=1024M,share=on \\\n    -machine memory-backend=mem0 \\\n"
    ));

    assert_eq!(
        start.command[2],
        "QEMU_OPTS=-m 4096 -object memory-backend-memfd,id=mem1,size=4096M,share=on -machine memory-backend=mem1 -smp 2"
    );
}

#[test]
fn a_size_from_the_configuration_stays() {
    let start = start(&SCRIPT.replace("-m 1024 ", "-m 10240 "));

    assert_eq!(start.command[2], "QEMU_OPTS=-smp 2");
}

#[test]
fn a_vm_without_a_window_needs_a_terminal() {
    assert!(start(&format!("{SCRIPT}    -nographic \\\n")).in_terminal);
}

#[test]
fn an_old_disk_is_dropped_before_the_start() {
    let dir = tempfile::tempdir().unwrap();
    let disk = dir.path().join("alpha.qcow2");
    std::fs::write(&disk, "old").unwrap();

    assert_eq!(
        start_vm(hub_with(None).console(), dir.path(), &disk).unwrap_err(),
        "the build has no start script"
    );
    assert!(!disk.exists());
}

#[test]
fn a_vm_that_fails_at_the_start_shows_why() {
    let hub = hub_with(None);
    let dir = tempfile::tempdir().unwrap();
    let start = |script: &str| {
        let bin = dir.path().join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let file = bin.join("run-alpha-vm");
        std::fs::write(&file, format!("#!/bin/sh\n{script}\n")).unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();

        start_vm(hub.console(), dir.path(), &dir.path().join("alpha.qcow2"))
    };

    assert_eq!(
        start("echo 'qemu: no such memory' >&2; exit 3").unwrap_err(),
        "it stopped right away (exit status: 3)"
    );
    assert_eq!(console_lines(&hub), ["qemu: no such memory"]);

    start("exit 0").unwrap();
    assert_eq!(console_lines(&hub), Vec::<String>::new());
}
