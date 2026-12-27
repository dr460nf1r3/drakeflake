use std::os::unix::fs::symlink;

use super::*;

const NOW: u64 = 100 * DAY;

fn links(ages: &[(u32, Option<u64>)]) -> Vec<Link> {
    ages.iter()
        .map(|(number, days)| Link {
            path: format!("/profiles/system-{number}-link").into(),
            target: format!("/nix/store/{number}-system"),
            modified: days.map(|days| NOW - days * DAY),
        })
        .collect()
}

fn doomed(links: &[Link], keep: u32, days: u32) -> Vec<Option<u32>> {
    Retention { keep, days }
        .doomed(Path::new("/profiles/system"), links, NOW)
        .into_iter()
        .map(number)
        .collect()
}

#[test]
fn the_newest_and_the_recent_generations_stay() {
    let links = links(&[
        (1, Some(10)),
        (2, Some(8)),
        (10, Some(0)),
        (4, Some(4)),
        (5, Some(2)),
    ]);

    assert_eq!(doomed(&links, 2, 5), [Some(2), Some(1)]);
    assert_eq!(doomed(&links, 0, 0), [Some(5), Some(4), Some(2), Some(1)]);
    assert_eq!(doomed(&links, 9, 0), []);
    assert_eq!(doomed(&links, 1, 30), []);
}

#[test]
fn nh_keeps_enough_to_spare_the_generation_in_use() {
    let links = links(&[(9, Some(1)), (7, Some(10)), (4, Some(20)), (2, Some(30))]);

    let kept = |keep, days, spared: &[&str]| {
        let spared: Vec<_> = spared.iter().map(|name| (*name).to_owned()).collect();

        Retention { keep, days }
            .sparing(Path::new("/profiles/system"), &links, &spared, NOW)
            .keep
    };

    assert_eq!(kept(1, 7, &["/nix/store/4-system"]), 3);
    assert_eq!(
        kept(1, 7, &["/nix/store/7-system", "/nix/store/2-system"]),
        4
    );
    assert_eq!(kept(3, 7, &["/nix/store/4-system"]), 3);
    assert_eq!(
        kept(1, 25, &["/nix/store/4-system"]),
        1,
        "it is recent enough"
    );
    assert_eq!(kept(2, 7, &["/nix/store/other"]), 2);
}

#[test]
fn an_old_copy_of_the_running_generation_needs_no_sparing() {
    let mut links = links(&[(9, Some(1)), (7, Some(10)), (4, Some(20))]);
    let running = links[0].target.clone();
    links[2].target.clone_from(&running);

    let kept = Retention { keep: 1, days: 7 }.sparing(
        Path::new("/profiles/system"),
        &links,
        &[running],
        NOW,
    );

    assert_eq!(kept.keep, 1);
}

#[test]
fn a_generation_without_a_date_stays() {
    assert_eq!(doomed(&links(&[(1, None), (2, Some(1))]), 1, 0), []);
}

#[test]
fn the_selected_generation_stays_after_a_roll_back() {
    let dir = tempfile::tempdir().unwrap();
    let profile = dir.path().join("system");
    for number in 1_u32..=3 {
        symlink(
            format!("/nix/store/{number}-system"),
            dir.path().join(format!("system-{number}-link")),
        )
        .unwrap();
    }

    symlink("/nix/store/other", dir.path().join("system-extra-1-link")).unwrap();

    symlink("system-1-link", &profile).unwrap();

    let links = generations_of(&profile);
    assert_eq!(links.len(), 3, "{links:?}");

    let later = links[0].modified.unwrap() + DAY;
    let gone: Vec<_> = Retention { keep: 1, days: 0 }
        .doomed(&profile, &links, later)
        .into_iter()
        .map(number)
        .collect();

    assert_eq!(gone, [Some(2)]);
}

#[test]
fn own_profiles_are_the_links_to_a_generation() {
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().join(".local/state/nix/profiles");
    std::fs::create_dir_all(&dir).unwrap();
    symlink("home-manager-4-link", dir.join("home-manager")).unwrap();
    symlink("/nix/store/abc-home", dir.join("home-manager-4-link")).unwrap();
    symlink("/nix/store/abc-old", dir.join("old")).unwrap();

    assert_eq!(own_profiles(home.path(), None), [dir.join("home-manager")]);
}

#[test]
fn the_profile_of_home_manager_is_found_in_the_home() {
    let home = tempfile::tempdir().unwrap();
    assert_eq!(home_profile(home.path(), None), None);

    let dir = home.path().join(".local/state/nix/profiles");
    std::fs::create_dir_all(&dir).unwrap();
    symlink("home-manager-3-link", dir.join("home-manager")).unwrap();

    assert_eq!(
        home_profile(home.path(), Some("alice")),
        Some(dir.join("home-manager"))
    );
}
