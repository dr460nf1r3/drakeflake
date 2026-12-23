/// One paragraph of the Markdown that nixpkgs documentation uses, without its markup.
#[must_use = "the text is only computed"]
pub fn plain_text(markdown: &str) -> String {
    let mut plain = String::with_capacity(markdown.len());
    let mut rest = markdown;

    while let Some(at) = rest.find(['`', '{', '[', '<', '*']) {
        let (before, from) = rest.split_at(at);
        plain.push_str(before);

        let after = code(from, &mut plain)
            .or_else(|| role(from))
            .or_else(|| link(from, &mut plain))
            .or_else(|| autolink(from, &mut plain))
            .or_else(|| emphasis(from, &mut plain));

        rest = after.unwrap_or_else(|| {
            let mut chars = from.chars();
            plain.extend(chars.next());
            chars.as_str()
        });
    }

    plain.push_str(rest);
    plain
}

fn code<'a>(from: &'a str, plain: &mut String) -> Option<&'a str> {
    let body = from.trim_start_matches('`');
    let (ticks, _) = from.split_at(from.len() - body.len());

    if ticks.is_empty() {
        return None;
    }

    let Some((inner, after)) = body.split_once(ticks) else {
        return Some(body);
    };

    plain.push_str(inner.trim());
    Some(after)
}

/// The `{option}` in front of a code span.
fn role(from: &str) -> Option<&str> {
    let (name, after) = from.strip_prefix('{')?.split_once('}')?;
    let known = !name.is_empty() && name.chars().all(|ch| ch.is_ascii_alphabetic());

    (known && after.starts_with('`')).then_some(after)
}

fn link<'a>(from: &'a str, plain: &mut String) -> Option<&'a str> {
    let (label, after) = from.strip_prefix('[')?.split_once("](")?;
    let (target, after) = after.split_once(')')?;

    if label.contains('[') || target.contains(char::is_whitespace) {
        return None;
    }

    if label.is_empty() {
        let anchor = target.trim_start_matches('#');
        plain.push_str(anchor.strip_prefix("opt-").unwrap_or(anchor));
    } else {
        plain.push_str(&plain_text(label));
    }

    Some(after)
}

fn autolink<'a>(from: &'a str, plain: &mut String) -> Option<&'a str> {
    let (target, after) = from.strip_prefix('<')?.split_once('>')?;

    if !target.starts_with("http") || target.contains(char::is_whitespace) {
        return None;
    }

    plain.push_str(target);
    Some(after)
}

fn emphasis<'a>(from: &'a str, plain: &mut String) -> Option<&'a str> {
    let marker = if from.starts_with("**") { "**" } else { "*" };
    let body = from.strip_prefix(marker)?;

    if plain.ends_with(char::is_alphanumeric) || body.starts_with(char::is_whitespace) {
        return None;
    }

    let (inner, after) = body.split_once(marker)?;

    if inner.is_empty()
        || inner.ends_with(char::is_whitespace)
        || after.starts_with(char::is_alphanumeric)
    {
        return None;
    }

    plain.push_str(&plain_text(inner));
    Some(after)
}
