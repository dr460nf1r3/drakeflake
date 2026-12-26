use drakeflake_edit::{EditError, add_to_shell, shell_packages};
use drakeflake_render::{PackageAttr, render_string};

/// With its quotes, since the address is written as a Nix string.
const NIXPKGS: &str = "\"@nixpkgs@\"";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Template {
    Empty,
    Rust,
    Python,
    JavaScript,
    Go,
    Cpp,
    Java,
}

impl Template {
    pub const ALL: [Self; 7] = [
        Self::Empty,
        Self::Rust,
        Self::Python,
        Self::JavaScript,
        Self::Go,
        Self::Cpp,
        Self::Java,
    ];

    /// The one shell of every template.
    pub const SHELL: &'static str = "default";

    #[must_use = "only names the template"]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::Rust => "rust",
            Self::Python => "python",
            Self::JavaScript => "javascript",
            Self::Go => "go",
            Self::Cpp => "cpp",
            Self::Java => "java",
        }
    }

    #[must_use = "only looks the name up"]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|template| template.as_str() == name)
    }

    const fn text(self) -> &'static str {
        match self {
            Self::Empty => include_str!("../templates/empty.nix"),
            Self::Rust => include_str!("../templates/rust.nix"),
            Self::Python => include_str!("../templates/python.nix"),
            Self::JavaScript => include_str!("../templates/javascript.nix"),
            Self::Go => include_str!("../templates/go.nix"),
            Self::Cpp => include_str!("../templates/cpp.nix"),
            Self::Java => include_str!("../templates/java.nix"),
        }
    }

    /// Those of the template, then those of `more` that it does not have.
    pub fn packages(self, more: &[PackageAttr]) -> Result<Vec<PackageAttr>, EditError> {
        let mut packages = shell_packages(self.text(), Self::SHELL)?;

        for package in more {
            if !packages.contains(package) {
                packages.push(package.clone());
            }
        }

        Ok(packages)
    }

    /// The `flake.nix` of a new project.
    pub fn flake(self, nixpkgs: &str, more: &[PackageAttr]) -> Result<String, EditError> {
        let own = self.packages(&[])?;

        more.iter()
            .filter(|package| !own.contains(package))
            .try_fold(
                self.text().replace(NIXPKGS, &render_string(nixpkgs)),
                |text, package| add_to_shell(&text, Self::SHELL, package),
            )
    }
}
