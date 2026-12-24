use super::*;

fn of(names: &[&str]) -> Vec<Category> {
    let names: Vec<String> = names.iter().map(|&name| name.to_owned()).collect();
    Category::of(&names)
}

#[test]
fn main_categories_are_mapped_once_and_others_are_ignored() {
    assert_eq!(
        of(&["Settings", "KDE", "System", "Utility"]),
        [Category::System, Category::Utilities]
    );
    assert_eq!(of(&["Qt", "GTK"]), []);
}

#[test]
fn a_media_app_is_listed_as_what_it_says_it_plays() {
    assert_eq!(of(&["AudioVideo", "Audio"]), [Category::Audio]);
    assert_eq!(of(&["AudioVideo"]), [Category::Audio, Category::Video]);
}
