use drakeflake_render::attr_separators;
use drakeflake_store::OptionDecl;
use drakeflake_validate::OptionType;

use crate::models::options::OptionModel;

const SECRET_ENDINGS: [&str; 7] = [
    "password",
    "passphrase",
    "secret",
    "token",
    "apikey",
    "privatekey",
    "psk",
];

impl OptionModel {
    /// `None` when `option` holds no secret, otherwise the option next to it that reads one from a file.
    pub(in crate::models::options) fn secret_file(&self, option: &OptionDecl) -> Option<String> {
        let name = option.name.as_str();
        let start = attr_separators(name).last().map_or(0, |dot| dot + 1);
        let (group, last) = name.split_at_checked(start)?;
        let lower = last.to_ascii_lowercase();

        let holds_text = matches!(
            OptionType::from(option.type_name.as_str()).kind(),
            "string" | "text"
        );

        if !holds_text || !SECRET_ENDINGS.iter().any(|ending| lower.ends_with(ending)) {
            return None;
        }

        let alternative = [
            format!("{last}File"),
            format!("{last}Path"),
            "hashedPasswordFile".to_owned(),
            "passwordFile".to_owned(),
        ]
        .into_iter()
        .find(|file| self.index.described(&format!("{group}{file}")).is_some());

        Some(alternative.unwrap_or_default())
    }
}
