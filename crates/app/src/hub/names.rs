/// The first names, and how many more there are.
pub(super) fn first_names(names: &[String], count: usize) -> String {
    let shown = names
        .iter()
        .take(count)
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(", ");

    match names.len().saturating_sub(count) {
        0 => shown,
        more => format!("{shown} and {more} more"),
    }
}
