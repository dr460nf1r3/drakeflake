use super::*;

#[test]
fn every_section_is_read_back_by_its_name() {
    for section in Section::ALL {
        assert_eq!(section.as_str().parse(), Ok(section));
    }

    "nowhere".parse::<Section>().unwrap_err();
}

#[test]
fn the_pages_are_those_of_the_sidebar() {
    let sidebar = include_str!("../../../../src/qml/main/sections.js");
    let field = |entry: &str, start: &str| {
        let (_, rest) = entry.split_once(start).unwrap();
        rest.split_once('"').unwrap().0.to_owned()
    };

    for section in Section::ALL {
        let name = format!("name: \"{}\"", section.as_str());
        let (_, entry) = sidebar.split_once(&name).unwrap();

        assert_eq!(section.title(), field(entry, "title: qsTr(\""), "{name}");
        assert_eq!(section.icon(), field(entry, "icon: \""), "{name}");
    }
}
