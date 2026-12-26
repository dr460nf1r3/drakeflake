use super::*;

fn record(staged: bool) -> Record {
    Record {
        settings: [(
            OptionName::from("a.enable"),
            Used {
                input: "true".to_owned(),
                mode: InputMode::Typed,
                staged,
            },
        )]
        .into(),
        packages: vec![UsedPackage {
            attr: "git".into(),
            home: None,
            staged,
        }],
        ..Record::default()
    }
}

#[test]
fn records_outlive_the_app() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("recipes/box.json");
    let mut memory = Memory::default();
    memory.put("steam", Some(record(true)));
    memory.tick("steam", "sign-in", Record::default());

    memory.save(&file).unwrap();
    assert_eq!(Memory::read(&file), memory);

    std::fs::write(&file, "{").unwrap();
    assert_eq!(Memory::read(&file), Memory::default());
}

#[test]
fn a_tick_can_be_taken_back() {
    let mut memory = Memory::default();
    memory.tick("steam", "sign-in", record(false));
    assert!(memory.get("steam").unwrap().ticked.contains("sign-in"));
    assert!(!memory.get("steam").unwrap().has_staged());

    memory.tick("steam", "sign-in", Record::default());
    assert!(memory.get("steam").unwrap().ticked.is_empty());
    assert_eq!(memory.get("steam").unwrap().settings.len(), 1);
}

#[test]
fn a_shared_setting_goes_to_the_other_recipe() {
    let mut memory = Memory::default();
    memory.put("one", Some(record(true)));
    memory.put("two", Some(record(false)));
    assert!(!memory.get("two").unwrap().has_staged());

    memory.put("one", None);

    assert!(memory.get("one").is_none());
    assert_eq!(memory.get("two"), Some(&record(true)));
}
