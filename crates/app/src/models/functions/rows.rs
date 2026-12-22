use drakeflake_functions::{Block, Function, Position, Source, TypeKind, TypeSection, blocks};
use qtbridge::QModelItem;
use serde::Serialize;
use serde_json::{Value, json};

use super::FunctionModel;
use crate::models::one_line;

const SUMMARY_WIDTH: usize = 200;

#[derive(Debug, Clone, Default, PartialEq, Eq, QModelItem, serde::Serialize)]
pub struct FunctionRow {
    pub path: String,
    pub summary: String,
    pub signature: String,
    pub builtin: bool,
}

#[derive(Serialize)]
struct FunctionDetails<'a> {
    known: bool,
    path: &'a str,
    #[serde(flatten)]
    function: Option<KnownFunction<'a>>,
}

#[derive(Serialize)]
struct KnownFunction<'a> {
    namespace: &'a str,
    summary: &'a str,
    blocks: Vec<Block>,
    doc_from: &'a str,
    signature: &'a str,
    takes: Option<TypeKind>,
    returns: Option<TypeKind>,
    args: &'a [String],
    builtin: bool,
    experimental: &'a str,
    impure: bool,
    aliases: &'a [String],
    attr: Option<PositionLink<'a>>,
    lambda: Option<PositionLink<'a>>,
    code: &'a str,
    manual: String,
}

#[derive(Serialize)]
struct PositionLink<'a> {
    file: &'a str,
    line: u32,
    url: String,
}

impl<'a> PositionLink<'a> {
    fn new(position: &'a Position, rev: &str) -> Self {
        Self {
            file: &position.file,
            line: position.line,
            url: position.url(rev).unwrap_or_default(),
        }
    }
}

impl FunctionModel {
    pub(super) fn row(&self, position: usize) -> Option<FunctionRow> {
        let function = self.index.get(position)?;

        Some(FunctionRow {
            path: function.path.clone(),
            summary: one_line(
                self.index.summary(position).unwrap_or_default(),
                SUMMARY_WIDTH,
            ),
            signature: function.signature.clone().unwrap_or_default(),
            builtin: function.builtin,
        })
    }

    pub(super) fn details_json(&self, path: &str) -> Value {
        let function = self
            .index
            .position(path)
            .and_then(|position| Some((position, self.index.get(position)?)));

        let Some((position, function)) = function else {
            return json!(FunctionDetails {
                known: false,
                path,
                function: None,
            });
        };

        let shape = self.index.shape(position);
        let rev = &self.index.source().rev;

        json!(FunctionDetails {
            known: true,
            path: &function.path,
            function: Some(KnownFunction {
                namespace: function.namespace().unwrap_or_default(),
                summary: self.index.summary(position).unwrap_or_default(),
                blocks: blocks(
                    &function.doc,
                    if function.signature.is_some() {
                        TypeSection::Hide
                    } else {
                        TypeSection::Keep
                    },
                ),
                doc_from: function.doc_from.as_deref().unwrap_or_default(),
                signature: function.signature.as_deref().unwrap_or_default(),
                takes: shape.takes,
                returns: shape.returns,
                args: &function.args,
                builtin: function.builtin,
                experimental: function.experimental.as_deref().unwrap_or_default(),
                impure: function.impure,
                aliases: &function.aliases,
                attr: function.attr.as_ref().map(|at| PositionLink::new(at, rev)),
                lambda: function
                    .lambda
                    .as_ref()
                    .map(|at| PositionLink::new(at, rev)),
                code: function.code.as_deref().unwrap_or_default(),
                manual: manual_url(function),
            }),
        })
    }
}

pub fn source_json(source: &Source) -> Value {
    let url = if source.rev.is_empty() {
        String::new()
    } else {
        format!("https://github.com/NixOS/nixpkgs/tree/{}", source.rev)
    };

    json!({
        "rev": source.rev,
        "date": source.date,
        "nix": source.nix,
        "url": url,
    })
}

fn manual_url(function: &Function) -> String {
    let path = &function.path;

    match path.strip_prefix("builtins.") {
        Some(name) => {
            format!("https://nix.dev/manual/nix/latest/language/builtins.html#builtins-{name}")
        }
        None if path.starts_with("lib.") => {
            format!("https://nixos.org/manual/nixpkgs/unstable/#function-library-{path}")
        }
        None => String::new(),
    }
}
