mod error;

use core::sync::atomic::{AtomicU64, Ordering};
use std::collections::HashMap;
use std::ffi::OsString;
use std::os::unix::ffi::{OsStrExt as _, OsStringExt as _};
use std::path::{Path, PathBuf};

use drakeflake_render::percent_decode;
pub use error::PortalError;
use futures_util::StreamExt as _;
use zbus::proxy::SignalStream;
use zbus::{Connection, Message, OwnedObjectPath, OwnedVariant, Proxy, Variant};

use super::Pick;

const PORTAL: &str = "org.freedesktop.portal.Desktop";
const PORTAL_PATH: &str = "/org/freedesktop/portal/desktop";
const CHOOSER: &str = "org.freedesktop.portal.FileChooser";
const REQUEST: &str = "org.freedesktop.portal.Request";
const CANCELLED: u32 = 1;

static NEXT_TOKEN: AtomicU64 = AtomicU64::new(1);

pub fn choose(title: &str, pick: &Pick, start: &Path) -> Result<Option<PathBuf>, PortalError> {
    zbus::block_on(ask(title, pick, start))
}

async fn ask(title: &str, pick: &Pick, start: &Path) -> Result<Option<PathBuf>, PortalError> {
    let connection = Connection::session()
        .await
        .map_err(|err| PortalError::NoBus(Box::new(err)))?;

    let token = format!(
        "drakeflake{}_{}",
        std::process::id(),
        NEXT_TOKEN.fetch_add(1, Ordering::Relaxed)
    );

    let sender = connection
        .unique_name()
        .map(|name| name.trim_start_matches(':').replace('.', "_"))
        .ok_or(PortalError::NoUniqueName)?;

    let expected = format!("{PORTAL_PATH}/request/{sender}/{token}");

    let mut responses = request_responses(&connection, &expected).await?;

    let mut options: HashMap<&str, Variant<'_>> = HashMap::new();
    options.insert("handle_token", Variant::from(token.as_str()));
    options.insert("modal", Variant::from(true));
    options.insert("current_folder", Variant::from(nul_terminated(start)));

    let method = match pick {
        Pick::Folder => {
            options.insert("directory", Variant::from(true));
            "OpenFile"
        }
        Pick::OpenFile => "OpenFile",
        Pick::SaveFile(name) => {
            options.insert("current_name", Variant::from(name.as_str()));
            "SaveFile"
        }
    };

    let chooser = Proxy::new(&connection, PORTAL, PORTAL_PATH, CHOOSER)
        .await
        .map_err(|err| PortalError::NoChooser(Box::new(err)))?;

    let handle: OwnedObjectPath =
        chooser
            .call(method, &("", title, options))
            .await
            .map_err(|source| PortalError::Call {
                method,
                source: Box::new(source),
            })?;

    if handle.as_str() != expected {
        responses = request_responses(&connection, handle.as_str()).await?;
    }

    let message = responses.next().await.ok_or(PortalError::Closed)?;

    chosen(&message)
}

fn chosen(answer: &Message) -> Result<Option<PathBuf>, PortalError> {
    let (code, mut results): (u32, HashMap<String, OwnedVariant>) = answer
        .body()
        .deserialize()
        .map_err(|err| PortalError::Answer(Box::new(err)))?;

    if code == CANCELLED {
        return Ok(None);
    }

    if code != 0 {
        return Err(PortalError::Failed(code));
    }

    let uris = results.remove("uris").ok_or(PortalError::NoFile)?;
    let uris = Vec::<String>::try_from(uris).map_err(|err| PortalError::Answer(Box::new(err)))?;

    first_path(&uris).map(Some)
}

fn first_path(uris: &[String]) -> Result<PathBuf, PortalError> {
    let uri = uris.first().ok_or(PortalError::NoFile)?;

    file_uri_path(uri).ok_or_else(|| PortalError::NotLocal(uri.clone()))
}

async fn request_responses(
    connection: &Connection,
    path: &str,
) -> Result<SignalStream<'static>, PortalError> {
    let request = Proxy::new(connection, PORTAL, path.to_owned(), REQUEST)
        .await
        .map_err(|source| PortalError::Watch {
            path: path.to_owned(),
            source: Box::new(source),
        })?;

    request
        .receive_signal("Response")
        .await
        .map_err(|source| PortalError::Watch {
            path: path.to_owned(),
            source: Box::new(source),
        })
}

fn nul_terminated(path: &Path) -> Vec<u8> {
    let mut bytes = path.as_os_str().as_bytes().to_vec();
    bytes.push(0);
    bytes
}

fn file_uri_path(uri: &str) -> Option<PathBuf> {
    let encoded = uri.strip_prefix("file://")?;
    Some(PathBuf::from(OsString::from_vec(percent_decode(encoded))))
}

#[cfg(test)]
mod tests;
