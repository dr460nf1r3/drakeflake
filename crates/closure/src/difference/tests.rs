use super::*;

const HASH: &str = "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil";

fn found(before: &[(&str, u64)], after: &[(&str, u64)]) -> Vec<(String, String, u64, u64)> {
    let full = |paths: &[(&str, u64)]| -> Vec<(String, u64)> {
        paths
            .iter()
            .map(|(name, size)| (format!("{HASH}-{name}"), *size))
            .collect()
    };

    let (before, after) = (full(before), full(after));

    difference(
        before.iter().map(|(path, size)| (path.as_str(), *size)),
        after.iter().map(|(path, size)| (path.as_str(), *size)),
    )
    .into_iter()
    .map(|row| {
        let versions = format!("{} > {}", row.old.join(","), row.new.join(","));
        (row.name, versions, row.old_size, row.new_size)
    })
    .collect()
}

#[test]
fn only_packages_that_come_go_or_change_their_version_are_listed() {
    let rows = found(
        &[
            ("git-2.51.0", 40),
            ("git-2.51.0-doc", 2),
            ("hello-2.12", 5),
            ("vim-9.1", 30),
            ("unit-git-1.service", 1),
        ],
        &[("git-2.52.0", 45), ("vim-9.1", 31), ("nginx-1.30", 7)],
    );

    assert_eq!(
        rows,
        [
            ("git".to_owned(), "2.51.0 > 2.52.0".to_owned(), 42, 45),
            ("hello".to_owned(), "2.12 > ".to_owned(), 5, 0),
            ("nginx".to_owned(), " > 1.30".to_owned(), 0, 7),
        ]
    );
}
