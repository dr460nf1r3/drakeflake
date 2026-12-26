use drakeflake_hardware::Mount;

use super::*;
use crate::tests::Fixture;

fn facts(chips: &[(u16, u8)]) -> Facts {
    Fixture::nixos()
        .on(Some(Cpu::Amd), &["BAT0"])
        .with_graphics(chips)
        .facts
        .unwrap()
}

#[test]
fn two_vendors_make_a_hybrid() {
    let hybrid = |chips| Need::HybridGraphics.is_met(&facts(chips));

    assert!(hybrid(&[(0x1002, 1), (0x10de, 2)]));
    assert!(!hybrid(&[(0x10de, 1), (0x10de, 2)]));
    assert!(!hybrid(&[(0x1002, 1), (0x8086, 2)]));
}

#[test]
fn the_file_system_of_the_homes_counts() {
    let mount = |point: &str, kind: &str| Mount {
        point: point.into(),
        kind: kind.to_owned(),
        device: "/dev/sda1".to_owned(),
        is_bind: false,
    };

    let mut facts = facts(&[]);
    facts.mounts = Some(vec![mount("/", "btrfs"), mount("/boot", "vfat")]);
    assert!(Need::Btrfs.is_met(&facts));

    facts.mounts = Some(vec![mount("/home", "zfs"), mount("/", "btrfs")]);
    assert!(!Need::Btrfs.is_met(&facts));
    assert!(Need::Zfs.is_met(&facts));
    assert!(Need::Snapshots.is_met(&facts));

    facts.mounts = Some(vec![mount("/", "ext4")]);
    assert!(!Need::Snapshots.is_met(&facts));
}
