use core::fmt;

/// Why a file is left alone, in words for the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditError {
    Syntax,
    NotFound,
    Several,
    Partly,
    Inherited,
    Condition,
    Computed,
    Comments,
    Expression,
    AlreadySet(String),
    NoSharedSet,
    Shape,
    ComputedSettings,
    NotInScope(&'static str),
    Broken,
    Priority,
    /// A name that only this file gives a meaning.
    Needs(String),
    OtherConfig,
    /// A name that stands for one option in a file of the system and for another in one of a user.
    Owner,
    HomeModule,
    /// A name that the file gives another meaning.
    Hidden(String),
    OtherForm,
    PackageTwice,
    PackageListed,
    NoList,
    /// Development shells of a project.
    NoShell,
    SeveralShells,
    NoShellList,
    /// Another setting of a `rec` set reads the name.
    Read(String),
}

impl fmt::Display for EditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Syntax => "The file has a syntax error.",
            Self::NotFound => "The place where the file sets this option was not found.",
            Self::Several => "The file sets this option in more than one place.",
            Self::Partly => "The file sets only parts of this option.",
            Self::Inherited => "The value comes from an inherit.",
            Self::Condition => "The value depends on a condition.",
            Self::Computed => "The setting is inside an expression.",
            Self::Comments => "The value holds comments, which would be lost.",
            Self::Expression => "The value is an expression, not a plain value.",
            Self::AlreadySet(name) => return write!(f, "The file already sets {name}."),
            Self::NoSharedSet => {
                "The new name belongs outside of the expression that holds the old one."
            }
            Self::Shape => "The file is not a module with a plain set of settings.",
            Self::ComputedSettings => "The settings of the file are inside an expression.",
            Self::NotInScope(name) => {
                return write!(
                    f,
                    "The value needs {name}, which the function of the file does not take."
                );
            }
            Self::Broken => "The change would leave the file with a syntax error.",
            Self::Priority => "The setting has a priority that DrakeFlake does not offer.",
            Self::Needs(name) => {
                return write!(
                    f,
                    "The value needs {name}, which only has a meaning in this file."
                );
            }
            Self::OtherConfig => {
                "The value reads config, which holds other settings in the other file."
            }
            Self::Owner => {
                "Neither the evaluation nor the file tells whether it belongs to the system or to a Home Manager user, and the name stands for another option in each."
            }
            Self::HomeModule => {
                "The file belongs to a Home Manager user, where the name stands for another option."
            }
            Self::Hidden(name) => {
                return write!(f, "The file gives the name {name} another meaning here.");
            }
            Self::OtherForm => {
                "The file does not list the package by its plain name. It can be changed there, for example with an override, or come from a variable."
            }
            Self::PackageTwice => "The file lists the package more than once.",
            Self::PackageListed => "The file lists the package already.",
            Self::NoList => "The file sets this option without a plain list outside of a condition.",
            Self::NoShell => "flake.nix has no plain mkShell call with this name.",
            Self::SeveralShells => "flake.nix has more than one shell with this name.",
            Self::NoShellList => "The shell has no plain list of packages.",
            Self::Read(name) => {
                return write!(f, "Another setting of the file reads {name}, so it would change too.");
            }
        })
    }
}

impl core::error::Error for EditError {}
