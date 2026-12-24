use super::*;

fn suggested(files: &[&str], title: &str) -> Vec<String> {
    let files: Vec<String> = files.iter().map(|&file| file.to_owned()).collect();

    suggested_packages(&files, title)
        .into_iter()
        .map(String::from)
        .collect()
}

#[test]
fn files_come_before_the_title() {
    assert_eq!(
        suggested(
            &[
                "pkgs/by-name/ri/ripgrep/package.nix",
                "pkgs/by-name/ri/ripgrep/fix.patch",
                "pkgs/top-level/all-packages.nix",
                "pkgs/by-name/README.md",
            ],
            "ripgrep, ripgrep-all: 15.1 -> 15.2",
        ),
        ["ripgrep", "ripgrep-all"]
    );
}

#[test]
fn a_title_names_a_package_only_before_its_colon() {
    let title = |title: &str| suggested(&[], title);

    assert_eq!(
        title("python3Packages.numpy: fix build"),
        ["python3Packages.numpy"]
    );
    assert_eq!(title("[Backport release-26.11] jq: 1.8"), ["jq"]);

    for text in [
        "nixos/firefox: document profiles",
        "treewide: format",
        "Update many things",
        "$(reboot): x",
        "",
    ] {
        assert!(title(text).is_empty(), "{text}");
    }
}
