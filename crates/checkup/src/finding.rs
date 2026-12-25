use core::ops::Range;

use drakeflake_render::OptionName;
use drakeflake_validate::Site;

use crate::useless::Useless;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    UnusedInput,
    SecondCopy,
    /// With the place of the other entry.
    RepeatedPackage {
        file: String,
        line: usize,
    },
    DeadCode,
    Lint,
    Useless(Useless),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub kind: Kind,
    /// Relative to the flake folder.
    pub file: String,
    pub site: Site,
    /// The input, the package, or the text of the tool.
    pub text: String,
    /// `None` when somebody has to change it by hand.
    pub fix: Option<Fix>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fix {
    RemoveInput(String),
    /// `parent.inputs.child` takes the input `target` of the flake.
    Follow {
        parent: String,
        child: String,
        target: String,
    },
    /// deadnix only fixes whole files.
    DeadCode,
    Replace(Replacement),
    RemoveSetting {
        /// As the file writes it, which a module of Home Manager does without the user.
        name: OptionName,
        option: OptionName,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Replacement {
    pub range: Range<usize>,
    /// What the range held, since the file may have changed.
    pub old: String,
    pub new: String,
}
