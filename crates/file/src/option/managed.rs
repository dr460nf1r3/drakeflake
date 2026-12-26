use std::borrow::Cow;

use drakeflake_render::{NixValue, render_value};
use drakeflake_state::{InputMode, ManagedOption, Priority};
use drakeflake_validate::{
    Editor, OptionType, ValueShape, parse_expression, parse_input, paths_from, value_shape,
    wrap_expression,
};

use super::priority;
use crate::error::FileError;

pub const OVERRIDE_PRIORITY: u32 = 90;

/// Wraps an expression so the type check sees module-system properties by their content.
const UNWRAP_PROPERTIES: &str = "let __drakeflakeUnwrap = v: \
    if builtins.isAttrs v && builtins.elem (v._type or \"\") [ \"if\" \"override\" \"order\" ] \
    then __drakeflakeUnwrap v.content \
    else if builtins.isAttrs v && (v._type or \"\") == \"merge\" && v.contents != [ ] \
    then __drakeflakeUnwrap (builtins.head v.contents) \
    else v; in __drakeflakeUnwrap ";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedValue {
    pub text: String,
    pub lines: Lines,
}

/// How continuation lines of a multi-line value are written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lines {
    Indented,
    /// Written as the user typed them, since indentation could change strings.
    Verbatim,
}

/// Kept out of drakeflake-plan, because these parts need the option's type and the renderer.
pub trait ManagedOptionExt {
    #[must_use = "only derives the shape from the type"]
    fn shape(&self) -> ValueShape;

    #[must_use = "only derives the priority from the type"]
    fn implicit_priority(&self) -> Priority;

    /// What an older version saved for `nixpkgs.config` can say Normal, which reads as Merge.
    #[must_use = "only reads the priority"]
    fn chosen_priority(&self) -> Option<Priority>;

    #[must_use = "only lists the choices"]
    fn priority_choices(&self) -> Vec<Priority>;

    #[must_use = "only returns the priority"]
    fn effective_priority(&self) -> Priority;

    /// Whether the value joins the other definitions, and hides none of them.
    #[must_use = "only reads the priority"]
    fn adds(&self) -> bool {
        matches!(
            self.effective_priority(),
            Priority::Merge | Priority::Before | Priority::After
        )
    }

    /// Drop a chosen priority equal to the implicit one, so the same setting is always stored the same way.
    #[must_use = "the value is consumed and only the result holds the change"]
    fn normalized(self) -> Self;

    fn check_settings(&self, name: &str) -> Result<(), FileError>;

    fn value(&self) -> Result<RenderedValue, FileError>;

    fn render(&self, name: &str) -> Result<RenderedValue, FileError>;

    /// The same for a specialisation, which inherits `base`.
    fn render_over(&self, base: Option<&Self>, name: &str) -> Result<RenderedValue, FileError>;

    fn check_source(&self) -> Result<String, FileError>;

    /// For a file from whose folder `leading` leads to the one its relative paths start in.
    #[must_use = "only builds the option"]
    fn with_paths_from(&self, leading: &str) -> Cow<'_, Self>
    where
        Self: Clone;
}

impl ManagedOptionExt for ManagedOption {
    fn shape(&self) -> ValueShape {
        value_shape(&self.type_name)
    }

    fn implicit_priority(&self) -> Priority {
        let ty = OptionType::from(self.type_name.as_str());
        let value = match self.mode {
            InputMode::Typed => parse_input(&ty, &self.input).ok(),
            InputMode::Expression => None,
        };

        implicit_priority(&ty, self.shape(), self.mode, value.as_ref())
    }

    fn chosen_priority(&self) -> Option<Priority> {
        self.priority.filter(|priority| {
            *priority != Priority::Normal || self.shape() != ValueShape::PackageConfig
        })
    }

    fn priority_choices(&self) -> Vec<Priority> {
        let implicit = self.implicit_priority();
        let choices = priority::choices(self.shape());
        let mut out = Vec::with_capacity(choices.len() + 1);

        if !choices.contains(&implicit) {
            out.push(implicit);
        }

        out.extend_from_slice(choices);
        out
    }

    fn effective_priority(&self) -> Priority {
        self.chosen_priority()
            .unwrap_or_else(|| self.implicit_priority())
    }

    fn normalized(mut self) -> Self {
        self.priority = self
            .chosen_priority()
            .filter(|priority| *priority != self.implicit_priority());

        self
    }

    fn check_settings(&self, name: &str) -> Result<(), FileError> {
        if let Some(priority) = self.chosen_priority()
            && priority != self.implicit_priority()
            && !priority::choices(self.shape()).contains(&priority)
        {
            return Err(FileError::PriorityNotApplicable(priority));
        }

        match &self.host {
            Some(host) if host.as_str().trim().is_empty() => Err(FileError::EmptyHost),
            Some(_) if !host_scope_allowed(name) => {
                Err(FileError::HostScopeNotAllowed(name.into()))
            }
            _ => Ok(()),
        }
    }

    fn value(&self) -> Result<RenderedValue, FileError> {
        match self.mode {
            InputMode::Typed => {
                let value = parse_input(&OptionType::from(self.type_name.as_str()), &self.input)?;

                Ok(RenderedValue {
                    text: render_value(&value),
                    lines: if matches!(value, NixValue::Raw(_)) {
                        Lines::Verbatim
                    } else {
                        Lines::Indented
                    },
                })
            }
            InputMode::Expression => Ok(RenderedValue {
                text: wrap_expression(&parse_expression(&self.input)?),
                lines: Lines::Verbatim,
            }),
        }
    }

    fn render(&self, name: &str) -> Result<RenderedValue, FileError> {
        self.check_settings(name)?;
        let value = self.value()?;

        Ok(RenderedValue {
            text: priority::apply(self.effective_priority(), value.text),
            lines: value.lines,
        })
    }

    fn render_over(&self, base: Option<&Self>, name: &str) -> Result<RenderedValue, FileError> {
        self.check_settings(name)?;
        let value = self.value()?;
        let base = base.map(Self::effective_priority);

        Ok(RenderedValue {
            text: priority::apply_over(self.effective_priority(), base, value.text),
            lines: value.lines,
        })
    }

    fn check_source(&self) -> Result<String, FileError> {
        let value = self.value()?;

        Ok(match self.mode {
            InputMode::Typed => value.text,
            InputMode::Expression => format!("({UNWRAP_PROPERTIES}{})", value.text),
        })
    }

    fn with_paths_from(&self, leading: &str) -> Cow<'_, Self> {
        let is_code = match self.mode {
            InputMode::Expression => true,
            InputMode::Typed => OptionType::from(self.type_name.as_str()).editor == Editor::Raw,
        };

        if !is_code {
            return Cow::Borrowed(self);
        }

        match paths_from(&self.input, leading) {
            Cow::Borrowed(_) => Cow::Borrowed(self),
            Cow::Owned(input) => Cow::Owned(Self {
                input,
                ..self.clone()
            }),
        }
    }
}

/// Never the host name itself, since the host condition reads it and would recurse.
#[must_use = "only checks the option name"]
pub fn host_scope_allowed(name: &str) -> bool {
    name != "networking.hostName" && name != "_module" && !name.starts_with("_module.")
}

fn implicit_priority(
    ty: &OptionType,
    shape: ValueShape,
    mode: InputMode,
    value: Option<&NixValue>,
) -> Priority {
    let scalar_editor = matches!(
        ty.editor,
        Editor::Bool
            | Editor::Int { min: _, max: _ }
            | Editor::Float
            | Editor::Str
            | Editor::Path
            | Editor::Enum(_)
            | Editor::Package
    );

    match (shape, value) {
        (_, Some(NixValue::Null)) => Priority::Override,
        (ValueShape::List | ValueShape::Attrs | ValueShape::PackageConfig, _) => Priority::Merge,
        (
            ValueShape::Scalar,
            None
            | Some(
                NixValue::Bool(_)
                | NixValue::Int(_)
                | NixValue::Float(_)
                | NixValue::Str(_)
                | NixValue::List(_)
                | NixValue::Attrs(_)
                | NixValue::Raw(_),
            ),
        ) => {
            if scalar_editor || mode == InputMode::Expression {
                Priority::Override
            } else {
                Priority::Normal
            }
        }
    }
}
