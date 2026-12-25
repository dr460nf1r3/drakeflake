use drakeflake_edit::{entries, indentation, insert_after, range_of, set_of};
use drakeflake_render::{is_identifier, render_attr_name, render_string};
use rnix::ast;
use rowan::ast::AstNode as _;

use super::{INPUTS, bindings, follow, insert_into};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewInput {
    pub name: String,
    /// As `flake.nix` takes it, for example `github:owner/repo`.
    pub url: String,
    /// Inputs of the new one that use the input of the same name in this flake.
    pub follows: Vec<String>,
}

impl NewInput {
    /// `None` when the name is taken or the file has a shape that is not edited.
    #[must_use = "the text is only built, nothing is written"]
    pub fn add_to(&self, text: &str) -> Option<String> {
        if bindings(text)
            .iter()
            .any(|known| known.path.first() == Some(&self.name))
        {
            return None;
        }

        let taken = self.taken_by_outputs(text)?;
        let url = format!(
            "{}.url = {};",
            render_attr_name(&self.name),
            render_string(&self.url)
        );

        let set = flake_entries(&taken)?
            .iter()
            .find(|(path, _)| path.as_slice() == [INPUTS])
            .and_then(|(_, node)| set_of(node));

        let declared = if let Some(set) = set {
            insert_into(&taken, &set, &url)?
        } else {
            let last = bindings(&taken).pop()?.range();
            insert_after(&taken, last.end, last.start, &format!("{INPUTS}.{url}"))
        };

        let done = self.follows.iter().try_fold(declared, |done, child| {
            follow(&done, &self.name, child, child)
        })?;

        rnix::Root::parse(&done).errors().is_empty().then_some(done)
    }

    /// The same change to paste by hand.
    #[must_use = "the text is only built, nothing is written"]
    pub fn lines(&self) -> String {
        let name = render_attr_name(&self.name);
        let url = format!("{INPUTS}.{name}.url = {};", render_string(&self.url));

        let follows = self.follows.iter().map(|child| {
            format!(
                "{INPUTS}.{name}.{INPUTS}.{}.follows = {};",
                render_attr_name(child),
                render_string(child)
            )
        });

        core::iter::once(url)
            .chain(follows)
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Nix calls `outputs` with every input, which a pattern without `...` refuses.
    fn taken_by_outputs(&self, text: &str) -> Option<String> {
        let (_, outputs) = flake_entries(text)?
            .into_iter()
            .find(|(path, _)| path.as_slice() == ["outputs"])?;

        let ast::Expr::Lambda(lambda) = outputs.value()? else {
            return None;
        };

        let ast::Param::Pattern(pattern) = lambda.param()? else {
            return Some(text.to_owned());
        };

        if pattern.ellipsis_token().is_some() {
            return Some(text.to_owned());
        }

        if !is_identifier(&self.name) {
            return None;
        }

        let last = range_of(pattern.pat_entries().last()?.syntax());
        let addition = indentation(text, last.start).map_or_else(
            || format!(", {}", self.name),
            |indentation| format!(",\n{indentation}{}", self.name),
        );

        let (before, after) = text.split_at_checked(last.end)?;
        Some(format!("{before}{addition}{after}"))
    }
}

fn flake_entries(text: &str) -> Option<Vec<(Vec<String>, ast::AttrpathValue)>> {
    let ast::Expr::AttrSet(flake) = rnix::Root::parse(text).tree().expr()? else {
        return None;
    };

    Some(entries(&flake))
}

#[cfg(test)]
mod tests;
