use std::fs::{self, File};
use std::io::{self, BufReader, Read as _};
use std::path::{Path, PathBuf};

use drakeflake_exec::Context;
use flate2::read::GzDecoder;
use serde::Serialize;

use crate::error::CatalogError;
use crate::languages::Languages;
use crate::manifest::Version;
use crate::{Catalog, icons, source, xml};

const APPS_FILE: &str = "apps.json";
const VERSION_FILE: &str = "version.json";
const ICONS_DIR: &str = "icons";
const MAX_LIST_BYTES: u64 = 256 * 1024 * 1024;

/// The downloaded list with its icons. It is replaced as a whole.
#[derive(Debug, Clone)]
pub struct Store {
    dir: PathBuf,
}

impl Store {
    #[must_use = "only names the folder"]
    pub const fn at(dir: PathBuf) -> Self {
        Self { dir }
    }

    #[must_use = "only names the folder"]
    pub fn icons(&self) -> PathBuf {
        self.dir.join(ICONS_DIR)
    }

    /// `None` before the first download.
    pub fn load(&self, languages: &Languages) -> Result<Option<Catalog>, CatalogError> {
        if let Some(catalog) = self.parsed().filter(|known| known.languages == *languages) {
            return Ok(Some(catalog));
        }

        if !self.dir.join(source::LIST).exists() {
            return Ok(None);
        }

        let catalog = read_list(&self.dir, languages)?;

        // Without the file the next start reads the list again.
        if let Err(error) =
            drakeflake_fs::atomic_write(&self.dir.join(APPS_FILE), &to_json(&catalog)?)
        {
            log::warn!("the list of apps is not kept: {error}");
        }

        Ok(Some(catalog))
    }

    /// The stored list stays until everything new is complete.
    pub fn download(&self, exec: &Context, languages: &Languages) -> Result<(), CatalogError> {
        let part = self.dir.with_extension("part");
        remove(&part)?;

        let replaced = build(&part, exec, languages).and_then(|()| self.replace(&part));

        if replaced.is_err()
            && let Err(error) = remove(&part)
        {
            log::warn!("{error}");
        }

        replaced
    }

    /// Whether another list than the stored one is published.
    pub fn has_newer(&self, exec: &Context) -> Result<bool, CatalogError> {
        let newest = source::manifest(exec)?;

        Ok(self.version().as_ref() != Some(newest.version()))
    }

    /// `None` for a list that an older DrakeFlake stored.
    fn version(&self) -> Option<Version> {
        let text = fs::read_to_string(self.dir.join(VERSION_FILE)).ok()?;

        serde_json::from_str(&text)
            .inspect_err(|error| log::warn!("the stored list of apps has no version: {error}"))
            .ok()
    }

    fn parsed(&self) -> Option<Catalog> {
        let text = fs::read_to_string(self.dir.join(APPS_FILE)).ok()?;

        serde_json::from_str(&text)
            .inspect_err(|error| log::warn!("reading the list of apps again: {error}"))
            .ok()
    }

    fn replace(&self, part: &Path) -> Result<(), CatalogError> {
        let old = self.dir.with_extension("old");
        remove(&old)?;

        match fs::rename(&self.dir, &old) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                return Err(CatalogError::Files(self.dir.clone(), error));
            }
            Ok(()) | Err(_) => {}
        }

        if let Err(error) = fs::rename(part, &self.dir) {
            fs::rename(&old, &self.dir).ok();
            return Err(CatalogError::Files(self.dir.clone(), error));
        }

        remove(&old)
    }
}

fn build(dir: &Path, exec: &Context, languages: &Languages) -> Result<(), CatalogError> {
    let used = |path: &Path| {
        let path = path.to_path_buf();
        move |error| CatalogError::Files(path, error)
    };

    let icons = dir.join(ICONS_DIR);
    fs::create_dir_all(&icons).map_err(used(&icons))?;

    let manifest = source::manifest(exec)?;
    source::download(exec, &manifest, source::LIST, &dir.join(source::LIST))?;
    let archive = dir.join(source::ICONS);
    source::download(exec, &manifest, source::ICONS, &archive)?;

    let count = File::open(&archive)
        .and_then(|file| icons::unpack(BufReader::new(file), &icons))
        .map_err(CatalogError::Archive)?;

    fs::remove_file(&archive).map_err(used(&archive))?;

    let catalog = read_list(dir, languages)?;

    if catalog.apps.is_empty() {
        return Err(CatalogError::NoApps);
    }

    log::info!("downloaded {} apps and {count} icons", catalog.apps.len());

    for (name, text) in [
        (APPS_FILE, to_json(&catalog)?),
        (VERSION_FILE, to_json(manifest.version())?),
    ] {
        let path = dir.join(name);
        fs::write(&path, text).map_err(used(&path))?;
    }

    Ok(())
}

fn read_list(dir: &Path, languages: &Languages) -> Result<Catalog, CatalogError> {
    let path = dir.join(source::LIST);
    let file = File::open(&path).map_err(|error| CatalogError::Files(path, error))?;
    let text = GzDecoder::new(BufReader::new(file)).take(MAX_LIST_BYTES);
    let mut catalog = xml::parse(BufReader::new(text), languages)?;
    let icons = dir.join(ICONS_DIR);

    for app in &mut catalog.apps {
        app.icon = app.icon.take().filter(|name| icons.join(name).is_file());
    }

    Ok(catalog)
}

fn to_json(value: &impl Serialize) -> Result<String, CatalogError> {
    serde_json::to_string(value).map_err(CatalogError::Json)
}

fn remove(dir: &Path) -> Result<(), CatalogError> {
    match fs::remove_dir_all(dir) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => {
            Err(CatalogError::Files(dir.to_path_buf(), error))
        }
        Ok(()) | Err(_) => Ok(()),
    }
}

#[cfg(test)]
mod tests;
