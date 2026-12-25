use super::built::{Source, bind_sources, sizes};
use super::*;
use crate::testing::path;

const GIB: u64 = 1024 * 1024 * 1024;
const OLD: &str = "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-glibc-2.42";
const NEW: &str = "/nix/store/1d4icczsczk1b0rszwn0sgin5qkl3hjm-nginx-1.30";

const ANSWER: &str = "@@drakeflake nix
Filesystem 1024-blocks Used Available Capacity Mounted on
/dev/vda1 20000000 15000000 4194304 75% /nix
@@drakeflake boot
Filesystem 1024-blocks Used Available Capacity Mounted on
/dev/vda2 500000 480000 20 96% /boot
@@drakeflake booted-kernel
linux-a/bzImage
@@drakeflake current-kernel
linux-a/bzImage
@@drakeflake booted-initrd
@@drakeflake current-initrd
initrd-a/initrd
@@drakeflake closure
/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-glibc-2.42
@@drakeflake missing
/srv/web
@@drakeflake end
";

fn node() -> NodeRoom {
    NodeRoom::from_lines(ANSWER.lines()).unwrap()
}

fn built(size: u64) -> BuiltSystem {
    BuiltSystem {
        closure: vec![(path(OLD), 50 * GIB), (path(NEW), size)],
        parts: [
            Some("linux-a/bzImage".to_owned()),
            Some("initrd-a/initrd".to_owned()),
            None,
        ],
        ..BuiltSystem::default()
    }
}

#[test]
fn only_paths_the_running_system_lacks_need_space() {
    assert_eq!(findings(&built(GIB), &node()), []);
}

#[test]
fn a_store_without_room_for_the_new_paths_is_full_and_one_that_ends_up_low_is_tight() {
    let free = 4 * GIB;

    assert_eq!(
        findings(&built(5 * GIB), &node()),
        [Finding::StoreFull(Space {
            need: 5 * GIB,
            free
        })]
    );
    assert_eq!(
        findings(&built(free), &node()),
        [Finding::StoreTight(Space { need: free, free })]
    );
}

#[test]
fn a_new_kernel_needs_a_reboot_and_room_in_boot() {
    let mut system = built(0);
    system.parts[0] = Some("linux-b/bzImage".to_owned());
    system.boot_sizes = [30_000, 90_000];

    assert_eq!(
        findings(&system, &node()),
        [
            Finding::BootFull(Space {
                need: 30_000,
                free: 20_480
            }),
            Finding::Reboot
        ]
    );
}

#[test]
fn only_missing_folders_of_the_nodes_own_containers_are_named() {
    let mut system = built(0);
    let source = |container: &str, path: &str| Source {
        container: container.to_owned(),
        path: path.to_owned(),
    };

    system.sources = vec![source("web", "/srv/web"), source("db", "/srv/db")];

    assert_eq!(
        findings(&system, &node()),
        [Finding::MissingSource {
            container: "web".to_owned(),
            path: "/srv/web".to_owned()
        }]
    );
}

#[test]
fn an_answer_that_was_cut_is_no_answer() {
    let cut: Vec<&str> = ANSWER.lines().take(12).collect();

    assert_eq!(NodeRoom::from_lines(cut), None);
}

#[test]
fn a_container_config_gives_the_host_side_of_its_binds() {
    let config = "PRIVATE_NETWORK=1\nEXTRA_NSPAWN_FLAGS=\" --bind=/srv/web:/var/www --bind-ro=/etc/certs:/certs --bind=-/run/maybe:/run/maybe --capability=all\"\n";

    assert_eq!(bind_sources(config), ["/srv/web", "/etc/certs"]);
}

#[test]
fn path_info_lines_give_paths_with_their_sizes() {
    let output = format!("{OLD}   \t   202272\nwarning: something\n");

    assert_eq!(sizes(&output), [(path(OLD), 202_272)]);
}

#[test]
fn this_machine_needs_a_reboot_for_another_kernel_and_the_folders_of_its_containers() {
    let run = tempfile::tempdir().unwrap();
    let there = run.path().to_str().unwrap().to_owned();

    for system in ["booted-system", "current-system"] {
        let system = run.path().join(system);
        std::fs::create_dir_all(&system).unwrap();
        std::os::unix::fs::symlink("linux-a/bzImage", system.join("kernel")).unwrap();
    }

    let mut system = built(0);
    system.parts[0] = Some("linux-b/bzImage".to_owned());
    system.sources = [there, "/no/such/folder".to_owned()]
        .map(|path| Source {
            container: "web".to_owned(),
            path,
        })
        .to_vec();

    assert_eq!(
        findings(&system, &NodeRoom::here(run.path(), Some(GIB), &system)),
        [
            Finding::Reboot,
            Finding::MissingSource {
                container: "web".to_owned(),
                path: "/no/such/folder".to_owned()
            }
        ]
    );
}
