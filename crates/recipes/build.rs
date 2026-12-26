//! Collects the recipes, so a new one needs only its file.

use std::path::Path;
use std::{env, fs, io};

const CONFLICTS: &str = "conflicts";

fn main() -> io::Result<()> {
    let root = env::var("CARGO_MANIFEST_DIR").map_err(io::Error::other)?;
    let out = env::var("OUT_DIR").map_err(io::Error::other)?;
    let data = Path::new(&root).join("data");

    println!("cargo::rerun-if-changed={}", data.display());

    let mut names = Vec::new();

    for entry in fs::read_dir(&data)? {
        let path = entry?.path();
        let is_data = path
            .extension()
            .is_some_and(|extension| extension == "toml");

        if let Some(name) = path.file_stem().and_then(|name| name.to_str())
            && is_data
            && name != CONFLICTS
        {
            names.push(name.to_owned());
        }
    }

    names.sort_unstable();

    let entries: Vec<String> = names
        .into_iter()
        .map(|name| {
            let file = data.join(format!("{name}.toml"));
            format!("(\"{name}\", include_str!(r\"{}\")),", file.display())
        })
        .collect();

    let code = format!(
        "const FILES: &[(&str, &str)] = &[\n{}\n];\n",
        entries.join("\n")
    );

    fs::write(Path::new(&out).join("files.rs"), code)
}
