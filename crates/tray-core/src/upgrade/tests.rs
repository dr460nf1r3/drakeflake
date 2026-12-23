use super::*;

fn record(notices: &[&str]) -> UpgradeRecord {
    UpgradeRecord {
        checked_at: 0,
        notices: notices.iter().map(|it| (*it).to_owned()).collect(),
    }
}

#[test]
fn only_notices_the_last_check_did_not_have_are_news() {
    let now = record(&["sound.enable", "services.old", "services.older"]);

    assert_eq!(unknown_in(&now, None).len(), 3);

    let news = unknown_in(&now, Some(&record(&["sound.enable"])));
    let (_, text) = notification(&news).unwrap();

    assert!(
        text.starts_with("services.old and 1 more change with"),
        "{text}"
    );
    assert_eq!(notification(&unknown_in(&now, Some(&now))), None);
}

#[test]
fn a_line_names_the_target_only_when_there_are_several() {
    let outdated = |target: Option<&str>, settings| {
        Outdated {
            target: target.map(str::to_owned),
            settings,
        }
        .note()
    };

    assert_eq!(
        outdated(None, 1),
        "1 setting to change for the newest inputs"
    );
    assert_eq!(
        outdated(Some("Servers"), 2),
        "Servers: 2 settings to change for the newest inputs"
    );
}
