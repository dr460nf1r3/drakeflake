use drakeflake_flake::Fix;

use super::*;

#[test]
fn each_flake_and_host_keeps_its_own_record() {
    let cache = tempfile::tempdir().unwrap();
    let file = |host: &str| UpgradeRecordFile::at(cache.path(), Path::new("/srv/infra"), host);

    let notices = [
        Notice {
            problem: Problem::Option {
                name: "sound.enable".into(),
                files: Vec::new(),
                fix: Fix::Remove,
            },
            text: "Remove it.".to_owned(),
            blocks: true,
        },
        Notice {
            problem: Problem::Other,
            text: "foo is deprecated\nUse bar.".to_owned(),
            blocks: false,
        },
    ];

    let record = UpgradeRecord::new(&notices, 7);
    assert_eq!(record.notices, ["sound.enable", "foo is deprecated"]);
    assert_eq!(file("alpha").read(), None);

    file("alpha").save(&record).unwrap();

    assert_eq!(file("alpha").read(), Some(record));
    assert_eq!(file("beta").read(), None);
}
