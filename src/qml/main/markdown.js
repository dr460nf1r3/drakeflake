.pragma library

// Qt's Markdown renders inline HTML: <img> loads its source and <a> links any
// scheme, and so do <https://...> autolinks and entities, which only yield text.
// A tag stays only where Qt surely sees code. Where the two readings could
// differ, it is escaped, which at worst shows &lt; inside of code.
function escapeRawHtml(markdown) {
    // Qt cuts off YAML front matter, together with a fence that starts in it.
    const reader = {
        fence: null,
        openSpan: false,
        table: false,
        lost: /^\s*---/.test(markdown)
    };

    return markdown.split(/\r\n?|\n/).map(line => {
        if (reader.lost)
            return escapeText(line);

        return reader.fence ? insideFence(reader, line) : outsideFence(reader, line);
    }).join("\n");
}

function insideFence(reader, line) {
    const fence = reader.fence;
    const indent = /^ */.exec(line)[0].length;
    const marker = line.replace(/^[ \t]+|[ \t]+$/g, "");
    const closes = marker.length >= fence.length && marker === fence.mark.repeat(marker.length);

    // A list item ends at a line with less indentation, and its fence with it.
    const leaves = indent < fence.indent && marker !== "";

    if (leaves || (closes && !/^ {0,3}[`~]/.test(line))) {
        reader.lost = true;
        return escapeText(line);
    }

    if (!closes)
        return line;

    reader.fence = null;

    // For Qt, a fence with a tab behind it is not the end.
    return " ".repeat(indent) + marker;
}

function outsideFence(reader, line) {
    const opening = /^( {0,3})(`{3,}(?=[^`]*$)|~{3,})/.exec(line);

    if (opening && !reader.table) {
        reader.openSpan = false;
        reader.fence = {
            indent: opening[1].length,
            mark: opening[2][0],
            length: opening[2].length
        };
        return line;
    }

    // It may open a fence inside of a list or a quote, or be a row of a table.
    if (/`{3}|~{3}/.test(line)) {
        reader.lost = true;
        return escapeText(line);
    }

    // Code spans can cross lines, but not an empty one.
    if (/^[ \t]*$/.test(line))
        reader.openSpan = reader.table = false;
    else if (line.includes("|"))
        reader.table = true;

    return reader.openSpan ? escapeText(line) : besideSpans(reader, line);
}

function besideSpans(reader, line) {
    // Every third part is a span, followed by its marks.
    const parts = line.split(/((`{1,2})(?:[^`]|[^`][^]*?[^`])\2(?!`))/);
    const unpaired = parts.some((part, index) => index % 3 === 0 && part.includes("`"));

    // A backslash hides a mark, and a table cell ends inside of a span.
    if (unpaired || (line.includes("`") && /\\`|\|/.test(line))) {
        reader.openSpan = true;
        return escapeText(line);
    }

    return parts.map((part, index) => index % 3 === 0 ? escapeText(part) : index % 3 === 1 ? part : "").join("");
}

// The backslash stands behind the "!", because one before it could be escaped itself.
function escapeText(text) {
    return text.replace(/!\[/g, "!\\[").split(/(<https?:\/\/[^\s<>]+>)/i).map((part, index) => index % 2 === 1 ? part : part.replace(/&(?!(?:#\d+|#x[0-9a-f]+|[a-z][a-z0-9]*);)/gi, "&amp;").replace(/</g, "&lt;")).join("");
}
