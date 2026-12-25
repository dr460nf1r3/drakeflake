use core::str::FromStr;

use serde::Serialize;

use crate::error::CacheError;

const SCHEME: &str = "https://";
/// The base64 of 32 bytes without its padding.
const KEY_DIGITS: usize = 43;

/// Without a slash at the end, so the same cache compares equal.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct CacheAddress(String);

/// An Ed25519 key as `trusted-public-keys` takes it, `name:base64`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CacheKey(String);

impl CacheAddress {
    #[must_use = "only reads the text"]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Caches name their key after their host, though nothing makes them.
    #[must_use = "only compares the names"]
    pub fn matches_key(&self, key: &str) -> bool {
        let host = self
            .0
            .trim_start_matches(SCHEME)
            .split(['/', ':'])
            .next()
            .unwrap_or_default();

        key.split(':')
            .next()
            .and_then(|name| name.strip_prefix(host))
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
    }
}

impl CacheKey {
    #[must_use = "only reads the text"]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for CacheAddress {
    type Err = CacheError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let text = text.trim().trim_end_matches('/');

        let valid = text.strip_prefix(SCHEME).is_some_and(|rest| {
            rest.starts_with(|first: char| first.is_ascii_alphanumeric())
                && rest.bytes().all(|byte| {
                    byte.is_ascii_alphanumeric()
                        || matches!(byte, b'.' | b'-' | b'_' | b'~' | b'/' | b':')
                })
        });

        if valid {
            Ok(Self(text.to_owned()))
        } else {
            Err(CacheError::Address)
        }
    }
}

impl FromStr for CacheKey {
    type Err = CacheError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let valid = text.split_once(':').is_some_and(|(name, key)| {
            !name.is_empty()
                && name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
                && is_ed25519(key)
        });

        if valid {
            Ok(Self(text.to_owned()))
        } else {
            Err(CacheError::Key)
        }
    }
}

fn is_ed25519(key: &str) -> bool {
    key.strip_suffix('=').is_some_and(|digits| {
        digits.len() == KEY_DIGITS
            && digits
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/'))
    })
}

#[cfg(test)]
mod tests;
