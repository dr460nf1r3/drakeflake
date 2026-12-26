use super::*;

#[test]
fn versions_and_wrappers_belong_to_their_kind() {
    for slow in [
        "firefox-unwrapped",
        "electron_43",
        "linux_6_18",
        "llvmPackages_21.clang-unwrapped",
        "kdePackages.qtwebengine",
        "gcc15",
    ] {
        assert!(builds_for_hours(&slow.into()), "{slow}");
    }

    for quick in ["waybar", "linux-pam", "firefoxpwa", "electronplayer"] {
        assert!(!builds_for_hours(&quick.into()), "{quick}");
    }
}
