//! Nix writes every value as an element with attributes and no text.

use std::collections::HashMap;

use anyhow::{Context as _, Result, bail};
use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RawPos {
    pub file: String,
    pub line: u32,
    pub column: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Collected {
    pub path: String,
    pub attr: Option<RawPos>,
    pub lambda: Option<RawPos>,
    pub args: Vec<String>,
}

#[derive(Debug, Default)]
struct Element {
    name: String,
    attributes: HashMap<String, String>,
    children: Vec<Self>,
}

impl Element {
    fn read(start: &BytesStart<'_>) -> Result<Self> {
        let attributes = start
            .attributes()
            .map(|attribute| {
                let attribute = attribute?;
                let value = attribute.normalized_value(XmlVersion::Implicit1_0)?;
                Ok((attribute.key.into_inner().to_owned(), value.into_owned()))
            })
            .collect::<Result<_>>()?;

        Ok(Self {
            name: start.name().into_inner().to_owned(),
            attributes,
            children: Vec::new(),
        })
    }

    fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes.get(name).map(String::as_str)
    }

    fn number(&self, name: &str) -> Option<u32> {
        self.attribute(name)?.parse().ok()
    }

    fn field(&self, name: &str) -> Option<&Self> {
        self.children
            .iter()
            .find(|child| child.name == "attr" && child.attribute("name") == Some(name))?
            .children
            .first()
    }
}

pub fn collected(text: &str) -> Result<Vec<Collected>> {
    let document = parse(text)?;
    let Some(list) = document.children.first().filter(|list| list.name == "list") else {
        bail!("the positions are not a list");
    };

    list.children
        .iter()
        .map(|item| {
            let path = item
                .field("path")
                .and_then(|value| value.attribute("value"))
                .context("an entry has no path")?;

            let lambda = item
                .field("lambda")
                .filter(|value| value.name == "function");

            Ok(Collected {
                path: path.to_owned(),
                attr: item.field("attr").and_then(attr_position),
                lambda: lambda.and_then(|function| {
                    Some(RawPos {
                        file: function.attribute("path")?.to_owned(),
                        line: function.number("line")?,
                        column: function.number("column")?,
                    })
                }),
                args: lambda.map(arguments).unwrap_or_default(),
            })
        })
        .collect()
}

fn attr_position(value: &Element) -> Option<RawPos> {
    (value.name == "attrs").then_some(())?;

    Some(RawPos {
        file: value.field("file")?.attribute("value")?.to_owned(),
        line: value.field("line")?.number("value")?,
        column: value.field("column")?.number("value")?,
    })
}

fn arguments(function: &Element) -> Vec<String> {
    function
        .children
        .iter()
        .flat_map(|pattern| match pattern.name.as_str() {
            "attrspat" => pattern
                .children
                .iter()
                .filter_map(|attr| attr.attribute("name"))
                .map(str::to_owned)
                .collect(),
            "varpat" => pattern
                .attribute("name")
                .map(str::to_owned)
                .into_iter()
                .collect(),
            _ => Vec::new(),
        })
        .collect()
}

fn parse(text: &str) -> Result<Element> {
    let mut reader = Reader::from_str(text);
    let mut stack = vec![Element::default()];

    loop {
        let finished = match reader.read_event()? {
            Event::Start(start) => {
                stack.push(Element::read(&start)?);
                continue;
            }
            Event::Empty(start) => Element::read(&start)?,
            Event::End(_) => stack
                .pop()
                .context("a closing tag without an opening one")?,
            Event::Eof => break,
            Event::Text(_)
            | Event::CData(_)
            | Event::Comment(_)
            | Event::Decl(_)
            | Event::PI(_)
            | Event::DocType(_)
            | Event::GeneralRef(_) => continue,
        };

        stack
            .last_mut()
            .context("a closing tag without an opening one")?
            .children
            .push(finished);
    }

    match stack.pop() {
        Some(document) if stack.is_empty() => document
            .children
            .into_iter()
            .next()
            .context("the XML has no document element"),
        _ => bail!("the XML ends inside an element"),
    }
}
