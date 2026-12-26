use std::collections::BTreeSet;

use drakeflake_hardware::{Cpu, Machine};

use super::modules::Module;

/// Module tokens the name of a machine cannot answer. The user picks between them.
const VARIANTS: [&str; 7] = [
    "nvidia",
    "hybrid",
    "amdgpu",
    "intelgpu",
    "igpu",
    "only",
    "integrated",
];
/// Words in the name of a machine that tell no two models apart.
const FILLER: [&str; 11] = [
    "laptop",
    "notebook",
    "computer",
    "pc",
    "carbon",
    "core",
    "ryzen",
    "mobile",
    "workstation",
    "amd",
    "intel",
];
/// From this length on, a mix of letters and digits such as `15ach6h` names one model alone.
const MODEL_ID: usize = 6;

/// The modules made for this model, or the one for its processor when there is none.
#[must_use = "only compares names"]
pub fn fitting<'a>(machine: &Machine, modules: &'a [Module]) -> Vec<&'a Module> {
    let vendor = vendor(&machine.vendor);
    let names = [&machine.model, &machine.board];

    let models: Vec<&Module> = modules
        .iter()
        .filter(|module| {
            module.name.split_once('-').is_some_and(|(maker, model)| {
                vendor.starts_with(maker)
                    && names
                        .iter()
                        .any(|name| fits(name, maker, model, machine.cpu))
            })
        })
        .collect();

    if !models.is_empty() {
        return models;
    }

    let processor = match machine.cpu {
        Some(Cpu::Amd) => "common-cpu-amd",
        Some(Cpu::Intel) => "common-cpu-intel-cpu-only",
        None => return Vec::new(),
    };

    modules
        .iter()
        .filter(|module| module.name == processor)
        .collect()
}

fn vendor(text: &str) -> String {
    let squashed = squash(text);

    if squashed.starts_with("hewlettpackard") {
        "hp".to_owned()
    } else if squashed.starts_with("microstar") {
        "msi".to_owned()
    } else {
        squashed
    }
}

/// Lower case letters and digits only.
fn squash(text: &str) -> String {
    text.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|ch| ch.to_ascii_lowercase())
        .collect()
}

fn fits(name: &str, maker: &str, model: &str, cpu: Option<Cpu>) -> bool {
    if squash(name) == squash(model) {
        return true;
    }

    let mut machine = tokens(name);
    let mut wanted = tokens(model);

    machine.remove(maker);

    if (wanted.remove("amd") && cpu != Some(Cpu::Amd))
        || (wanted.remove("intel") && cpu != Some(Cpu::Intel))
    {
        return false;
    }

    wanted.retain(|token| !VARIANTS.contains(&token.as_str()));

    let names_the_model = wanted.iter().any(|token| is_model_id(token));
    let says_it_all = machine
        .iter()
        .all(|token| wanted.contains(token) || FILLER.contains(&token.as_str()));

    !wanted.is_empty() && wanted.is_subset(&machine) && (names_the_model || says_it_all)
}

fn is_model_id(token: &str) -> bool {
    token.len() >= MODEL_ID
        && token.bytes().any(|byte| byte.is_ascii_digit())
        && token.bytes().any(|byte| byte.is_ascii_alphabetic())
}

/// Lower case words, with one form for `Gen 9`, `9th Gen` and `9th`, and one for `845 G8` and `845g8`.
fn tokens(text: &str) -> BTreeSet<String> {
    let lower = text.to_ascii_lowercase();
    let mut words = lower
        .split(|ch: char| !ch.is_ascii_alphanumeric())
        .map(|word| word.strip_suffix("series").unwrap_or(word))
        .filter(|word| !word.is_empty())
        .peekable();

    let mut found = BTreeSet::new();

    while let Some(word) = words.next() {
        let token = if let Some(number) = ordinal(word) {
            words.next_if_eq(&"gen");
            format!("gen{number}")
        } else if word == "gen"
            && let Some(number) = words.next_if(|next| is_number(next))
        {
            format!("gen{number}")
        } else if is_number(word)
            && let Some(generation) =
                words.next_if(|next| next.strip_prefix('g').is_some_and(is_number))
        {
            format!("{word}{generation}")
        } else {
            word.to_owned()
        };

        found.insert(token);
    }

    found
}

fn ordinal(word: &str) -> Option<&str> {
    ["st", "nd", "rd", "th"]
        .iter()
        .find_map(|suffix| word.strip_suffix(suffix))
        .filter(|number| is_number(number))
}

fn is_number(word: &str) -> bool {
    !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_digit())
}

#[cfg(test)]
mod tests;
