//! Apps with names, descriptions and icons, from the list that drakeflake-appstream makes of nixpkgs.

mod category;
mod error;
mod icons;
mod languages;
mod manifest;
mod source;
mod store;
mod xml;

pub use category::Category;
pub use error::CatalogError;
pub use languages::Languages;
use serde::{Deserialize, Serialize};
pub use store::Store;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Catalog {
    pub languages: Languages,
    /// When the list was made, in ISO 8601. Empty when the list does not say.
    pub built: String,
    pub apps: Vec<App>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct App {
    pub id: String,
    /// The attribute in nixpkgs.
    pub attr: String,
    pub name: String,
    pub summary: String,
    pub description: Vec<String>,
    pub categories: Vec<Category>,
    pub icon: Option<String>,
    /// The name of the icon in the icon themes of desktops.
    pub theme_icon: Option<String>,
    pub homepage: Option<String>,
}
