//! The words that the app explains, read from the script of the interface.

#[cfg(test)]
mod tests;

const SCRIPT: &str = include_str!("../../../src/qml/main/glossary.js");

pub fn has(term: &str) -> bool {
    SCRIPT.contains(&format!("case \"{term}\":"))
}
