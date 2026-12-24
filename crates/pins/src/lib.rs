//! Packages from another nixpkgs and modules of nixos-hardware: finds, downloads and suggests them.

mod error;
mod fetch;
mod hardware;
mod suggest;

pub use error::PinsError;
pub use fetch::{Fetched, fetch, newest, versions};
pub use hardware::{Cpu, Machine, Module, fitting, modules};
pub use suggest::suggested_packages;
