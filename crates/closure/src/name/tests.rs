use super::*;

fn parts(path: &str) -> [String; 3] {
    let StoreName {
        name,
        version,
        output,
    } = StoreName::of(path);

    [name, version, output]
}

#[test]
fn a_store_path_splits_into_name_version_and_output() {
    assert_eq!(
        parts("/nix/store/aaaa-bash-interactive-5.3p20-man"),
        ["bash-interactive", "5.3p20", "man"]
    );
    assert_eq!(
        parts("/nix/store/aaaa-libreoffice-26.8.3.1-wrapped"),
        ["libreoffice", "26.8.3.1-wrapped", ""]
    );
    assert_eq!(
        parts("/nix/store/aaaa-unit-dbus.service"),
        ["unit-dbus.service", "", ""]
    );
    assert_eq!(parts("/nix/store/aaaa-ends-"), ["ends-", "", ""]);
}

#[test]
fn a_suffix_does_not_make_another_release() {
    let release = |path| StoreName::of(path).release().to_owned();

    assert_eq!(release("/nix/store/aaaa-qemu-11.1.2-ga"), "11.1.2");
    assert_eq!(
        release("/nix/store/aaaa-qemu-11.1.2_fish-completions"),
        "11.1.2"
    );
    assert_eq!(release("/nix/store/aaaa-glibc-2.42-67"), "2.42-67");
    assert_eq!(
        release("/nix/store/aaaa-statix-0.6.0-unstable-2026-11-20"),
        "0.6.0-unstable-2026-11-20"
    );
}

#[test]
fn a_name_without_a_version_has_a_short_label() {
    let label = |path: &str| StoreName::of(path).label();

    assert_eq!(label("/nix/store/a-git-2.50"), "git 2.50");
    assert_eq!(label("/nix/store/a-etc"), "etc");
}
