mod error;

use std::collections::HashMap;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

pub use error::PortalError;
use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

use super::Pick;

const PORTAL: &str = "org.freedesktop.portal.Desktop";
const PORTAL_PATH: &str = "/org/freedesktop/portal/desktop";
const CHOOSER: &str = "org.freedesktop.portal.FileChooser";
const REQUEST: &str = "org.freedesktop.portal.Request";
const CANCELLED: u32 = 1;

static NEXT_TOKEN: AtomicU64 = AtomicU64::new(1);

pub fn choose(title: &str, pick: &Pick, start: &Path) -> Result<Option<PathBuf>, PortalError> {
    let connection = Connection::session().map_err(|err| PortalError::NoBus(Box::new(err)))?;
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

    let mut responses = request_responses(&connection, &expected)?;

    let mut options: HashMap<&str, Value<'_>> = HashMap::new();
    options.insert("handle_token", Value::from(token.as_str()));
    options.insert("modal", Value::from(true));
    options.insert("current_folder", Value::from(nul_terminated(start)));

    let method = match pick {
        Pick::Folder => {
            options.insert("directory", Value::from(true));
            "OpenFile"
        }
        Pick::SaveFile(name) => {
            options.insert("current_name", Value::from(name.as_str()));
            "SaveFile"
        }
    };

    let chooser = Proxy::new(&connection, PORTAL, PORTAL_PATH, CHOOSER)
        .map_err(|err| PortalError::NoChooser(Box::new(err)))?;

    let handle: OwnedObjectPath =
        chooser
            .call(method, &("", title, options))
            .map_err(|source| PortalError::Call {
                method,
                source: Box::new(source),
            })?;

    if handle.as_str() != expected {
        responses = request_responses(&connection, handle.as_str())?;
    }

    let message = responses.next().ok_or(PortalError::Closed)?;
    let (code, results): (u32, HashMap<String, OwnedValue>) = message
        .body()
        .deserialize()
        .map_err(|err| PortalError::Answer(Box::new(err)))?;

    if code == CANCELLED {
        return Ok(None);
    }

    if code != 0 {
        return Err(PortalError::Failed(code));
    }

    let uris = results
        .get("uris")
        .map(|value| Vec::<String>::try_from(value.clone()));

    match uris {
        None => Err(PortalError::NoFile),
        Some(Err(err)) => Err(PortalError::Uris(Box::new(err))),
        Some(Ok(uris)) => first_path(&uris).map(Some),
    }
}

fn first_path(uris: &[String]) -> Result<PathBuf, PortalError> {
    let uri = uris.first().ok_or(PortalError::NoFile)?;

    file_uri_path(uri).ok_or_else(|| PortalError::NotLocal(uri.clone()))
}

fn request_responses(
    connection: &Connection,
    path: &str,
) -> Result<zbus::blocking::proxy::SignalIterator<'static>, PortalError> {
    let request = Proxy::new(connection, PORTAL, path.to_owned(), REQUEST).map_err(|source| {
        PortalError::Watch {
            path: path.to_owned(),
            source: Box::new(source),
        }
    })?;

    request
        .receive_signal("Response")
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
    let mut bytes = Vec::with_capacity(encoded.len());
    let mut rest = encoded.as_bytes();

    while let Some((&first, tail)) = rest.split_first() {
        let decoded = match (first, tail) {
            (b'%', [high, low, ..]) => hex_value(*high)
                .zip(hex_value(*low))
                .map(|(high, low)| ((high << 4_u32) | low, 2_usize)),
            _ => None,
        };

        if let Some((byte, used)) = decoded {
            bytes.push(byte);
            rest = tail.get(used..).unwrap_or_default();
        } else {
            bytes.push(first);
            rest = tail;
        }
    }

    Some(PathBuf::from(std::ffi::OsStr::from_bytes(&bytes)))
}

const fn hex_value(digit: u8) -> Option<u8> {
    match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        b'A'..=b'F' => Some(digit - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
