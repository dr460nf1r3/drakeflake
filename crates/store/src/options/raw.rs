use drakeflake_render::OptionName;
use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_json::Value;

use super::OptionDecl;
use crate::raw::{Lenient, present};

const PASSWD_ENTRY_CLAUSE: &str = ", not containing newlines or colons";

#[derive(Deserialize)]
pub struct RawOption {
    #[serde(default, deserialize_with = "present")]
    description: Option<Doc>,
    #[serde(default, rename = "type")]
    type_name: Lenient<String>,
    #[serde(default, deserialize_with = "present")]
    default: Option<Doc>,
    #[serde(default, deserialize_with = "present")]
    example: Option<Doc>,
    #[serde(default)]
    declarations: Lenient<Vec<Declaration>>,
    #[serde(default, rename = "readOnly")]
    read_only: Lenient<bool>,
    #[serde(flatten)]
    _rest: IgnoredAny,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Doc {
    Text(String),
    Literal(Literal),
    Other(Value),
}

/// A `literalExpression` or `literalMD` value.
#[derive(Deserialize)]
struct Literal {
    #[serde(rename = "_type")]
    _kind: IgnoredAny,
    #[serde(default)]
    text: Lenient<String>,
    #[serde(flatten)]
    _rest: IgnoredAny,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Declaration {
    Path(String),
    Link(Link),
    Other(IgnoredAny),
}

#[derive(Deserialize)]
struct Link {
    #[serde(default, deserialize_with = "present")]
    name: Option<Lenient<String>>,
    #[serde(default)]
    url: Lenient<String>,
    #[serde(flatten)]
    _rest: IgnoredAny,
}

impl RawOption {
    pub fn into_option(self, name: String) -> Option<OptionDecl> {
        if name.is_empty() || name.starts_with('_') {
            return None;
        }

        let templated = name.contains('<') || name.contains('*');

        Some(OptionDecl {
            name: OptionName::new(name),
            description: self.description.and_then(Doc::text).unwrap_or_default(),
            type_name: self.type_name.valid().map_or_else(
                || "unspecified".to_owned(),
                // The " or " of the clause reads as a choice of types.
                |text| text.replace(PASSWD_ENTRY_CLAUSE, ""),
            ),
            default_text: self.default.and_then(Doc::text),
            example_text: self.example.and_then(Doc::text),
            declarations: self
                .declarations
                .valid()
                .unwrap_or_default()
                .into_iter()
                .filter_map(Declaration::text)
                .collect(),
            read_only: self.read_only.valid().unwrap_or(false),
            templated,
        })
    }
}

impl Doc {
    fn text(self) -> Option<String> {
        match self {
            Self::Text(text) => Some(text),
            Self::Literal(literal) => literal.text.valid(),
            Self::Other(value) => Some(serde_json::to_string_pretty(&value).unwrap_or_default()),
        }
    }
}

impl Declaration {
    fn text(self) -> Option<String> {
        match self {
            Self::Path(path) => Some(path),
            Self::Link(link) => link.name.map_or_else(|| link.url.valid(), Lenient::valid),
            Self::Other(IgnoredAny) => None,
        }
    }
}
