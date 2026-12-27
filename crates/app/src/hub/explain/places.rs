use std::path::{Component, Path, PathBuf};

use drakeflake_explain::Place;

use super::Surroundings;
use crate::hub::editor::{Location, defined_at, local_copy};

/// A place that is in no file, such as `«string»`, has no location.
pub(super) fn location(place: &Place, flake_dir: Option<&Path>) -> Option<Location> {
    let path = path_of(&place.file)?;

    let own = flake_dir.and_then(|dir| own_file(&path, dir));

    let display = own.as_deref().zip(flake_dir).map_or_else(
        || path.clone(),
        |(own, dir)| {
            let inside = own.strip_prefix(dir).unwrap_or(own);
            inside.to_string_lossy().into_owned()
        },
    );

    Some(Location {
        local: own.is_some(),
        file: own.unwrap_or_else(|| PathBuf::from(path)),
        line: place.line,
        display,
    })
}

/// Nix names only the files of a definition. The line is that of the first one in the file, and 0
/// when it is not found.
pub(super) fn definitions(
    option: &str,
    files: Vec<String>,
    flake_dir: Option<&Path>,
) -> Vec<Location> {
    files
        .into_iter()
        .filter_map(|file| location(&Place { file, line: 0 }, flake_dir))
        .map(|found| {
            // A module can name any path, also a device that never ends.
            let line = found
                .file
                .is_file()
                .then(|| std::fs::read_to_string(&found.file).ok())
                .flatten()
                .and_then(|text| defined_at(&text, option))
                .unwrap_or(found.line);

            Location { line, ..found }
        })
        .collect()
}

/// Every line of the flake that holds `text`.
pub(super) fn lines_with(text: &str, around: &Surroundings<'_>) -> Vec<Location> {
    let Some(dir) = around.flake_dir.as_deref() else {
        return Vec::new();
    };

    drakeflake_file::nix_files(around.exec, dir)
        .into_iter()
        .filter_map(|file| {
            let source = std::fs::read_to_string(&file).ok()?;
            let line = source.lines().position(|line| line.contains(text))?;
            let display = file.strip_prefix(dir).unwrap_or(&file).to_string_lossy();

            Some(Location {
                display: display.into_owned(),
                line: line.saturating_add(1),
                local: true,
                file,
            })
        })
        .collect()
}

/// The newer versions of Nix write `«path:/nix/store/…?narHash=…»/lib/modules.nix`.
fn path_of(file: &str) -> Option<String> {
    let Some((source, inside)) = file.strip_prefix('«').and_then(|rest| rest.split_once('»'))
    else {
        return file.starts_with('/').then(|| file.to_owned());
    };

    let (_, folder) = source.split_once(':')?;
    let folder = folder.split('?').next()?;
    let folder = folder.strip_prefix("//").unwrap_or(folder);

    (folder.starts_with('/') && !inside.is_empty()).then(|| format!("{folder}{inside}"))
}

/// Determinate Nix names the file in the folder of the flake, the others name its copy in the store.
fn own_file(path: &str, flake_dir: &Path) -> Option<PathBuf> {
    local_copy(path, flake_dir).or_else(|| {
        let file = Path::new(path);

        let plain = file
            .components()
            .all(|part| !matches!(part, Component::ParentDir));

        (plain && file.starts_with(flake_dir) && file.is_file()).then(|| file.to_path_buf())
    })
}
