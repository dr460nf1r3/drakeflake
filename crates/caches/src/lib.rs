//! Binary caches: their addresses and keys, and what they answer.

mod ask;
mod entry;
mod error;
mod known;

pub use ask::{CacheInfo, Cachix, CachixName, cachix, holds, info};
pub use entry::{CacheAddress, CacheKey};
pub use error::CacheError;
pub use known::{KNOWN, Known};
