use super::*;

/// As many as the search shows at once.
const SHOWN: usize = 3;

fn finds(query: &str, count: usize, id: &str) -> bool {
    INTENT
        .find(query, count, |_| true)
        .iter()
        .any(|hit| hit.target == Target::Recipe(id))
}

#[test]
fn every_recipe_is_found_by_its_title_and_its_words() {
    for recipe in drakeflake_recipes::recipes() {
        assert!(
            finds(&recipe.title, SHOWN, &recipe.id),
            "the title of {} does not find it",
            recipe.id
        );

        // Others can be filler such as "apps", which only the search of the page takes.
        let word = recipe.keywords.split_whitespace().next().unwrap();
        assert!(
            finds(word, usize::MAX, &recipe.id),
            "{word} does not find {}",
            recipe.id
        );
    }
}
