/// One variant per reason, so rules that report different problems keep a reason each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    AllowWithoutReason,
    AllowUnknown,
    AllowUnused,
    Placeholder,
    Stub,
    BareComponent,
    BlankBeforeComment,
    LongDoc,
    LongBodyComment,
    LongComment,
    CommentStyle,
    CommentedCode,
    DocRepeatsName,
    ParamRepeatsName,
    EmptyReturns,
    Divider,
    DraftInternals,
    Filler,
    FunctionTypes,
    HeaderTour,
    KnownTerm,
    MissingFunction,
    Restating,
    Semicolon,
    SeparateStatements,
    UiText,
    Untranslated,
    /// From `rules/*.yml`.
    Structure {
        name: &'static str,
        why: &'static str,
    },
    VariantLabel,
}

impl Rule {
    /// The rule names an `allow` directive can suppress.
    pub const CHECKED: [&str; 19] = [
        Self::Placeholder.name(),
        Self::BareComponent.name(),
        Self::BlankBeforeComment.name(),
        Self::LongComment.name(),
        Self::CommentStyle.name(),
        Self::CommentedCode.name(),
        Self::DocRepeatsName.name(),
        Self::DraftInternals.name(),
        Self::Filler.name(),
        Self::FunctionTypes.name(),
        Self::HeaderTour.name(),
        Self::KnownTerm.name(),
        Self::MissingFunction.name(),
        Self::Restating.name(),
        Self::Semicolon.name(),
        Self::SeparateStatements.name(),
        Self::UiText.name(),
        Self::Untranslated.name(),
        Self::VariantLabel.name(),
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::AllowWithoutReason => "allow-without-reason",
            Self::AllowUnknown => "allow-unknown-rule",
            Self::AllowUnused => "allow-unused",
            Self::Placeholder | Self::Stub => "no-llm-artifacts",
            Self::BareComponent => "no-bare-component",
            Self::BlankBeforeComment => "blank-before-comment",
            Self::LongDoc | Self::LongBodyComment | Self::LongComment => "max-comment-lines",
            Self::CommentStyle => "comment-style",
            Self::CommentedCode => "no-commented-out-code",
            Self::DocRepeatsName | Self::ParamRepeatsName | Self::EmptyReturns => {
                "no-restating-doc"
            }
            Self::Divider | Self::Filler => "no-filler-comments",
            Self::DraftInternals => "no-draft-internals",
            Self::FunctionTypes => "qml-function-types",
            Self::HeaderTour => "no-header-tour",
            Self::KnownTerm => "known-term",
            Self::MissingFunction => "no-missing-function",
            Self::Restating => "no-restating-comment",
            Self::Semicolon => "no-comment-semicolon",
            Self::SeparateStatements => "separate-statements",
            Self::Structure { name, why: _ } => name,
            Self::UiText => "ui-text",
            Self::Untranslated => "no-untranslated-text",
            Self::VariantLabel => "no-variant-label",
        }
    }

    pub const fn why(self) -> &'static str {
        match self {
            Self::AllowWithoutReason => "An exception nobody can explain is soon a habit.",
            Self::AllowUnknown => "A misspelled rule suppresses nothing and hides that it does.",
            Self::AllowUnused => "A stale exception outlives the code it was written for.",
            Self::Placeholder => {
                "Elision markers mean code was skipped or truncated. The file may be incomplete."
            }
            Self::Stub => "Stubs load and pass review but fail at runtime.",
            Self::BareComponent => "The wrapper avoids a fault of the control or checks its input.",
            Self::BlankBeforeComment => {
                "A comment glued to the code above reads as part of it, not as the heading of the step below."
            }
            Self::LongDoc => {
                "Doc comments are read in hover popups. Past a few lines they are skipped."
            }
            Self::LongBodyComment => {
                "A long explanation inside a function means the code is not saying enough itself, or the text is padding."
            }
            Self::LongComment => "Long comments are skipped by readers and drift from the code.",
            Self::CommentStyle => {
                "One comment style per purpose, so the style says nothing on its own and tools treat every comment alike."
            }
            Self::CommentedCode => {
                "Dead code in comments rots, confuses readers about what runs, and git already keeps the history."
            }
            Self::DocRepeatsName => {
                "A doc comment that restates the signature costs reading time and adds nothing the editor does not already show."
            }
            Self::ParamRepeatsName => "The name and type already say this.",
            Self::EmptyReturns => "The return type already says this.",
            Self::Divider => {
                "Dividers and labels like \"// Helpers\" structure a file that is too big. Names and files should carry the structure."
            }
            Self::DraftInternals => "Readers would need the keys and the current target.",
            Self::Filler => {
                "Phrases like \"This method\", \"simply\", \"note that\" and \"in order to\" pad comments without adding information."
            }
            Self::FunctionTypes => {
                "The QML compiler skips untyped functions, and callers cannot see what goes in and comes out."
            }
            Self::HeaderTour => {
                "QML structure is visible in the code. A header tour doubles the reading and goes stale on rename."
            }
            Self::KnownTerm => "The page fails to load, or the word has no explanation.",
            Self::MissingFunction => "The page loads, and the error comes only when the line runs.",
            Self::Restating => {
                "What-comments repeat the code, double the reading and go stale when the code changes."
            }
            Self::Semicolon => {
                "Clauses chained with `;` read like generated text and usually pack two thoughts into one line."
            }
            Self::SeparateStatements => "Cramped steps blur together and hide where one step ends.",
            Self::Structure { name: _, why } => why,
            Self::UiText => "Equal things read the same on every page.",
            Self::Untranslated => "Literal labels are shown in one language only.",
            Self::VariantLabel => {
                "Backticked variant names restate the match arm and go stale when the arm changes."
            }
        }
    }
}
