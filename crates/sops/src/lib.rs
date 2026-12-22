//! What a file encrypted with sops shows without its key. Nothing here decrypts.

mod file;

pub use file::{Encrypted, Format};
