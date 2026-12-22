#[must_use = "reading the theme name has no other effect"]
pub fn desktop_theme_name() -> Option<String> {
    let path = drakeflake_fs::config_home()?.join("kdeglobals");

    match std::fs::read_to_string(&path) {
        Ok(text) => theme_name_from_kdeglobals(&text),
        Err(err) => {
            log::debug!("no desktop theme: cannot read {}: {err}", path.display());
            None
        }
    }
}

pub fn theme_name_from_kdeglobals(text: &str) -> Option<String> {
    let mut section = "";
    let mut color_scheme = None;
    let mut look_and_feel = None;

    for line in text.lines().map(str::trim) {
        if let Some(name) = line
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            section = name;
            continue;
        }

        let Some((key, value)) = line.split_once('=') else {
            continue;
        };

        let value = value.trim();

        match (section, key.trim()) {
            ("General", "ColorScheme") if !value.is_empty() => {
                color_scheme = Some(value.to_owned());
            }
            ("KDE", "LookAndFeelPackage") if !value.is_empty() => {
                look_and_feel = Some(value.to_owned());
            }
            _ => {}
        }
    }

    color_scheme.or(look_and_feel)
}
