use std::io::BufRead;

use quick_xml::escape::resolve_predefined_entity;
use quick_xml::events::{BytesRef, BytesStart, Event};
use quick_xml::{Reader, XmlVersion};

use crate::category::Category;
use crate::error::CatalogError;
use crate::icons::{is_icon_name, is_theme_icon_name};
use crate::languages::Languages;
use crate::{App, Catalog};

const APP_KINDS: [&str; 2] = ["desktop-application", "console-application"];
const ICON_WIDTH: &str = "64";
const MAX_LINE: usize = 300;
const MAX_PARAGRAPH: usize = 4000;
const MAX_PARAGRAPHS: usize = 60;

struct List<'a, R> {
    reader: Reader<R>,
    buffer: Vec<u8>,
    languages: &'a Languages,
}

struct Element {
    name: String,
    attributes: Vec<(String, String)>,
}

enum Node {
    Open(Element),
    Text(String),
    Close,
}

/// A text with the rank of its language.
type Ranked<T> = Option<(usize, T)>;

#[derive(Default)]
struct Draft {
    id: String,
    attr: String,
    name: Ranked<String>,
    summary: Ranked<String>,
    description: Ranked<Vec<String>>,
    categories: Vec<String>,
    icon: Option<String>,
    theme_icon: Option<String>,
    homepage: Option<String>,
}

impl<R> List<'_, R>
where
    R: BufRead,
{
    /// `None` at the end of the list.
    fn next(&mut self) -> Result<Option<Node>, CatalogError> {
        loop {
            self.buffer.clear();

            let node = match self.reader.read_event_into(&mut self.buffer)? {
                Event::Start(start) => Node::Open(Element::read(&start)?),
                Event::End(_) => Node::Close,
                Event::Text(text) => Node::Text(text.into_inner().into_owned()),
                Event::CData(text) => Node::Text(text.into_inner().into_owned()),
                Event::GeneralRef(reference) => Node::Text(resolve(&reference)?),
                Event::Eof => return Ok(None),
                Event::Empty(_)
                | Event::Comment(_)
                | Event::Decl(_)
                | Event::PI(_)
                | Event::DocType(_) => continue,
            };

            return Ok(Some(node));
        }
    }

    /// The text of the open element and of everything in it.
    fn text(&mut self) -> Result<String, CatalogError> {
        let mut collected = String::new();
        let mut depth = 1_usize;

        while depth > 0 {
            match self.next()?.ok_or(CatalogError::CutOff)? {
                Node::Open(_) => depth += 1,
                Node::Close => depth -= 1,
                Node::Text(text) => collected.push_str(&text),
            }
        }

        Ok(collected)
    }

    fn skip(&mut self) -> Result<(), CatalogError> {
        self.text().map(drop)
    }

    fn app(&mut self) -> Result<Option<App>, CatalogError> {
        let mut draft = Draft::default();

        loop {
            match self.next()?.ok_or(CatalogError::CutOff)? {
                Node::Open(element) => self.field(&mut draft, &element)?,
                Node::Close => return Ok(draft.finish()),
                Node::Text(_) => {}
            }
        }
    }

    fn field(&mut self, draft: &mut Draft, element: &Element) -> Result<(), CatalogError> {
        let rank = self.languages.rank(element.attribute("xml:lang"));

        match (element.name.as_str(), rank) {
            ("id", _) => draft.id = clean(&self.text()?, MAX_LINE),
            ("pkgname", _) => draft.attr = clean(&self.text()?, MAX_LINE),
            ("name", Some(rank)) => {
                keep(&mut draft.name, rank, clean(&self.text()?, MAX_LINE));
            }
            ("summary", Some(rank)) => {
                keep(&mut draft.summary, rank, clean(&self.text()?, MAX_LINE));
            }
            ("description", Some(rank)) => {
                keep(&mut draft.description, rank, self.paragraphs()?);
            }
            ("categories", _) => draft.categories = self.categories()?,
            ("icon", _)
                if element.attribute("type") == Some("cached")
                    && element.attribute("width") == Some(ICON_WIDTH) =>
            {
                draft.icon = Some(self.text()?).filter(|name| is_icon_name(name));
            }
            ("icon", _) if element.attribute("type") == Some("stock") => {
                draft.theme_icon = Some(self.text()?).filter(|name| is_theme_icon_name(name));
            }
            ("url", _) if element.attribute("type") == Some("homepage") => {
                draft.homepage =
                    Some(clean(&self.text()?, MAX_LINE)).filter(|url| is_web_address(url));
            }
            _ => self.skip()?,
        }

        Ok(())
    }

    fn paragraphs(&mut self) -> Result<Vec<String>, CatalogError> {
        let mut found = Vec::new();
        let mut depth = 1_usize;

        while depth > 0 {
            match self.next()?.ok_or(CatalogError::CutOff)? {
                Node::Open(element) => match element.name.as_str() {
                    "p" => found.push(clean(&self.text()?, MAX_PARAGRAPH)),
                    "li" => {
                        let item = clean(&self.text()?, MAX_PARAGRAPH);
                        found.extend((!item.is_empty()).then(|| format!("• {item}")));
                    }
                    _ => depth += 1,
                },
                Node::Close => depth -= 1,
                Node::Text(_) => {}
            }
        }

        found.retain(|text| !text.is_empty());
        found.truncate(MAX_PARAGRAPHS);
        Ok(found)
    }

    fn categories(&mut self) -> Result<Vec<String>, CatalogError> {
        let mut found = Vec::new();

        loop {
            match self.next()?.ok_or(CatalogError::CutOff)? {
                Node::Open(_) => found.push(self.text()?),
                Node::Close => return Ok(found),
                Node::Text(_) => {}
            }
        }
    }
}

impl Element {
    fn read(start: &BytesStart<'_>) -> Result<Self, quick_xml::Error> {
        let attributes = start
            .attributes()
            .map(|attribute| {
                let attribute = attribute?;
                let key = attribute.key.into_inner().to_owned();
                Ok((
                    key,
                    attribute
                        .normalized_value(XmlVersion::Implicit1_0)?
                        .into_owned(),
                ))
            })
            .collect::<Result<_, quick_xml::Error>>()?;

        Ok(Self {
            name: start.name().into_inner().to_owned(),
            attributes,
        })
    }

    fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
}

impl Draft {
    fn finish(self) -> Option<App> {
        let (_, name) = self.name.filter(|(_, name)| !name.is_empty())?;

        (!self.id.is_empty() && !self.attr.is_empty()).then(|| App {
            id: self.id,
            attr: self.attr,
            name,
            summary: self.summary.map(|(_, text)| text).unwrap_or_default(),
            description: self.description.map(|(_, text)| text).unwrap_or_default(),
            categories: Category::of(&self.categories),
            icon: self.icon,
            theme_icon: self.theme_icon,
            homepage: self.homepage,
        })
    }
}

pub fn parse(source: impl BufRead, languages: &Languages) -> Result<Catalog, CatalogError> {
    let mut list = List {
        reader: Reader::from_reader(source),
        buffer: Vec::new(),
        languages,
    };

    let mut built = String::new();
    let mut apps = Vec::new();

    while let Some(node) = list.next()? {
        let Node::Open(element) = node else {
            continue;
        };

        match element.name.as_str() {
            "components" => element
                .attribute("time")
                .unwrap_or_default()
                .clone_into(&mut built),
            "component"
                if element
                    .attribute("type")
                    .is_some_and(|kind| APP_KINDS.contains(&kind)) =>
            {
                apps.extend(list.app()?);
            }
            _ => list.skip()?,
        }
    }

    apps.sort_by_cached_key(|app| (app.name.to_lowercase(), app.attr.clone(), app.id.clone()));
    apps.dedup_by(|next, app| next.attr == app.attr && next.id == app.id);

    Ok(Catalog {
        languages: languages.clone(),
        built,
        apps,
    })
}

fn keep<T>(best: &mut Ranked<T>, rank: usize, value: T) {
    if best.as_ref().is_none_or(|(known, _)| rank < *known) {
        *best = Some((rank, value));
    }
}

fn resolve(reference: &BytesRef<'_>) -> Result<String, quick_xml::Error> {
    if let Some(ch) = reference.resolve_char_ref()? {
        return Ok(ch.to_string());
    }

    Ok(resolve_predefined_entity(reference)
        .unwrap_or_default()
        .to_owned())
}

/// Strangers write these texts, and one could hide a part with control or direction characters.
fn clean(text: &str, max: usize) -> String {
    let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");

    joined
        .chars()
        .filter(|ch| {
            !ch.is_control() && !matches!(ch, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
        .take(max)
        .collect()
}

fn is_web_address(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://")
}

#[cfg(test)]
mod tests;
