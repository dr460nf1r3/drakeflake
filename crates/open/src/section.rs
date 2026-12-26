use core::fmt;
use core::str::FromStr;

use serde::{Deserialize, Serialize};

/// The pages a request may open, named as in `sections.js`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "&'static str")]
pub enum Section {
    Overview,
    Options,
    Tree,
    Configured,
    Home,
    Packages,
    Recipes,
    Functions,
    Generations,
    Actions,
    Cleanup,
    Services,
    Installed,
    Vulnerabilities,
    Inputs,
    Caches,
    Upgrade,
    Checkup,
    Pulls,
    DevShells,
    Fleet,
    Secrets,
    Impermanence,
    History,
    Changes,
    Log,
    Settings,
    Docs,
    About,
}

struct Page {
    name: &'static str,
    title: &'static str,
    icon: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownSection(String);

impl Section {
    pub const ALL: [Self; 29] = [
        Self::Overview,
        Self::Options,
        Self::Tree,
        Self::Configured,
        Self::Home,
        Self::Packages,
        Self::Recipes,
        Self::Functions,
        Self::Generations,
        Self::Actions,
        Self::Cleanup,
        Self::Services,
        Self::Installed,
        Self::Vulnerabilities,
        Self::Inputs,
        Self::Caches,
        Self::Upgrade,
        Self::Checkup,
        Self::Pulls,
        Self::DevShells,
        Self::Fleet,
        Self::Secrets,
        Self::Impermanence,
        Self::History,
        Self::Changes,
        Self::Log,
        Self::Settings,
        Self::Docs,
        Self::About,
    ];

    const fn page(self) -> Page {
        match self {
            Self::Overview => page("overview", "Overview", "go-home"),
            Self::Options => page("options", "Options", "view-list-details"),
            Self::Tree => page("tree", "Tree View", "view-list-tree"),
            Self::Configured => page("configured", "Configured", "dialog-ok"),
            Self::Home => page("home", "Home Manager", "user"),
            Self::Packages => page("packages", "Packages", "package"),
            Self::Recipes => page("recipes", "Recipes", "view-pim-tasks"),
            Self::Functions => page("functions", "Functions", "code-function"),
            Self::Generations => page("generations", "Generations", "view-history"),
            Self::Actions => page("actions", "Actions", "run-build"),
            Self::Cleanup => page("cleanup", "Cleanup", "edit-clear-all"),
            Self::Services => page("services", "Services", "view-process-system"),
            Self::Installed => page("installed", "Installed", "drive-harddisk"),
            Self::Vulnerabilities => page("vulnerabilities", "Vulnerabilities", "tools-report-bug"),
            Self::Inputs => page("inputs", "Inputs", "download"),
            Self::Caches => page("caches", "Binary Caches", "internet-services"),
            Self::Upgrade => page("upgrade", "Upgrade Assistant", "arrow-up-double"),
            Self::Checkup => page("checkup", "Check-Up", "tools-check-spelling"),
            Self::Pulls => page("pulls", "Pull Requests", "vcs-merge-request"),
            Self::DevShells => page("devshells", "Dev Shells", "code-context"),
            Self::Fleet => page("fleet", "Fleet", "network-connect"),
            Self::Secrets => page("secrets", "Secrets", "lock"),
            Self::Impermanence => page("impermanence", "Impermanence", "edit-clear-history"),
            Self::History => page("history", "History", "document-revert"),
            Self::Changes => page("changes", "Changes", "document-edit"),
            Self::Log => page("log", "Console", "dialog-scripts"),
            Self::Settings => page("settings", "Settings", "configure"),
            Self::Docs => page("docs", "Documentation", "documentation"),
            Self::About => page("about", "About", "help-hint"),
        }
    }

    #[must_use = "only names the page"]
    pub const fn as_str(self) -> &'static str {
        self.page().name
    }

    #[must_use = "only names the page"]
    pub const fn title(self) -> &'static str {
        self.page().title
    }

    #[must_use = "only names the icon"]
    pub const fn icon(self) -> &'static str {
        self.page().icon
    }
}

impl From<Section> for &'static str {
    fn from(section: Section) -> Self {
        section.as_str()
    }
}

impl FromStr for Section {
    type Err = UnknownSection;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|section| section.as_str() == name)
            .ok_or_else(|| UnknownSection(name.to_owned()))
    }
}

impl TryFrom<String> for Section {
    type Error = UnknownSection;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        name.parse()
    }
}

impl fmt::Display for UnknownSection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "no page named \"{}\"", self.0)
    }
}

impl core::error::Error for UnknownSection {}

const fn page(name: &'static str, title: &'static str, icon: &'static str) -> Page {
    Page { name, title, icon }
}

#[cfg(test)]
mod tests;
