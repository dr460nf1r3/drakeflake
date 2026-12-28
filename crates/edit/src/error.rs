use thiserror::Error;

/// Why a file is left alone, in words for the user.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum EditError {
    #[error("The file has a syntax error.")]
    Syntax,
    #[error("The place where the file sets this option was not found.")]
    NotFound,
    #[error("The file sets this option in more than one place.")]
    Several,
    #[error("The file sets only parts of this option.")]
    Partly,
    #[error("The value comes from an inherit.")]
    Inherited,
    #[error("The value depends on a condition.")]
    Condition,
    #[error("The setting is inside an expression.")]
    Computed,
    #[error("The value holds comments, which would be lost.")]
    Comments,
    #[error("The value is an expression, not a plain value.")]
    Expression,
    #[error("The file already sets {0}.")]
    AlreadySet(String),
    #[error("The new name belongs outside of the expression that holds the old one.")]
    NoSharedSet,
    #[error("The file is not a module with a plain set of settings.")]
    Shape,
    #[error("The settings of the file are inside an expression.")]
    ComputedSettings,
    #[error("The value needs {0}, which the function of the file does not take.")]
    NotInScope(&'static str),
    #[error("The change would leave the file with a syntax error.")]
    Broken,
    #[error("The setting has a priority that DrakeFlake does not offer.")]
    Priority,
    /// A name that only this file gives a meaning.
    #[error("The value needs {0}, which only has a meaning in this file.")]
    Needs(String),
    #[error("The value reads config, which holds other settings in the other file.")]
    OtherConfig,
    /// A name that stands for one option in a file of the system and for another in one of a user.
    #[error(
        "Neither the evaluation nor the file tells whether it belongs to the system or to a Home Manager user, and the name stands for another option in each."
    )]
    Owner,
    #[error("The file belongs to a Home Manager user, where the name stands for another option.")]
    HomeModule,
    /// A name that the file gives another meaning.
    #[error("The file gives the name {0} another meaning here.")]
    Hidden(String),
    #[error(
        "The file does not list the package by its plain name. It can be changed there, for example with an override, or come from a variable."
    )]
    OtherForm,
    #[error("The file lists the package more than once.")]
    PackageTwice,
    #[error("The file lists the package already.")]
    PackageListed,
    #[error("The file sets this option without a plain list outside of a condition.")]
    NoList,
    /// Development shells of a project.
    #[error("flake.nix has no plain mkShell call with this name.")]
    NoShell,
    #[error("flake.nix has more than one shell with this name.")]
    SeveralShells,
    #[error("The shell has no plain list of packages.")]
    NoShellList,
    /// Another setting of a `rec` set reads the name.
    #[error("Another setting of the file reads {0}, so it would change too.")]
    Read(String),
}
