use drakeflake_render::PackageAttr;

/// Each takes hours on a usual machine.
const SLOW: [&str; 17] = [
    "chromium",
    "clang",
    "electron",
    "firefox",
    "gcc",
    "ghc",
    "librewolf",
    "linux",
    "linux_latest",
    "linux_zen",
    "llvm",
    "qtwebengine",
    "rustc",
    "swift",
    "thunderbird",
    "ungoogled-chromium",
    "webkitgtk",
];

/// Whether packages of this kind are known to build for hours.
#[must_use = "only looks at the name"]
pub fn builds_for_hours(attr: &PackageAttr) -> bool {
    let name = attr.as_str().rsplit('.').next().unwrap_or(attr.as_str());
    let name = name.strip_suffix("-unwrapped").unwrap_or(name);
    let name = name.trim_end_matches(|ch: char| ch.is_ascii_digit() || matches!(ch, '_' | '-'));

    SLOW.contains(&name)
}

#[cfg(test)]
mod tests;
