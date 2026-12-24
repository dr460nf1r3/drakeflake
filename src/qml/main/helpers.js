.pragma library
.import QtQml as QtQml
.import "sections.js" as Sections

function changeKey(kind, name, specialisation) {
    const key = kind + ":" + name;
    return specialisation ? "specialisation:" + specialisation + ":" + key : key;
}

// NixOS docs use MyST roles ({option}`x`) that Qt's Markdown does not know.
function docText(markdown) {
    return escapeRawHtml(guideText(markdown));
}

// The app's own guide is trusted, so its inline HTML (<kbd>, <em>) is rendered. Flake text goes through docText.
function guideText(markdown) {
    if (!markdown)
        return "";

    // Qt would fetch a remote image of any flake input's documentation as soon as it is shown.
    return markdown.replace(/!\[([^\]]*)\](\([^)]*\)|\[[^\]]*\])?/g, "$1").replace(/\{(option|var|env|command|file|manpage|code)\}`([^`]*)`/g, "`$2`").replace(/\[\]\(#(?:opt-)?([^)\s]+)\)/g, "`$1`").replace(/:::\s*\{\.(\w+)\}/g, "**$1:**").replace(/^:::\s*$/gm, "");
}

// Qt's Markdown renders inline HTML: <img> loads its source and <a> links any
// scheme, and so do <https://...> autolinks and entities, which only yield text.
function escapeRawHtml(markdown) {
    let fence = "";
    return markdown.split("\n").map(line => {
        const marker = /^ {0,3}(`{3,}|~{3,})/.exec(line);
        if (fence) {
            if (marker && marker[1][0] === fence[0] && marker[1].length >= fence.length)
                fence = "";
            return line;
        }
        if (marker) {
            fence = marker[1];
            return line;
        }
        return line.split(/(`+[^`]+?`+)/).map((part, index) => index % 2 === 1 ? part : escapeOutsideCode(part)).join("");
    }).join("\n");
}

function escapeOutsideCode(text) {
    return text.split(/(<https?:\/\/[^\s<>]+>)/i).map((part, index) => index % 2 === 1 ? part : part.replace(/&(?!(?:#\d+|#x[0-9a-f]+|[a-z][a-z0-9]*);)/gi, "&amp;").replace(/</g, "&lt;")).join("");
}

// StyledText hands back an href with the escaping of `link()` still in it.
function unescapeHtml(text) {
    return String(text).replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&quot;/g, "\"").replace(/&amp;/g, "&");
}

// Links come from flake inputs: file:// or a custom handler could open local files or programs.
function externalLink(url) {
    const target = unescapeHtml(url);
    return /^https?:\/\//i.test(target) ? target : "";
}

function openExternal(url) {
    const target = externalLink(url);

    if (target !== "")
        Qt.openUrlExternally(target);
    else
        console.warn("not opening a link that is not http(s):", unescapeHtml(url));
}

function escapeHtml(text) {
    return String(text).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
}

// Tooltips and InlineMessages guess rich text from the first tag, so the span forces it and flake text stays escaped.
function richText(text) {
    return "<span>" + escapeHtml(text) + "</span>";
}

// For flake text placed into an app-written Markdown string: a backslash makes each mark literal.
function escapeMarkdown(text) {
    return String(text).replace(/[\\`*_\[\]()!<>#&~|]/g, "\\$&");
}

// The href is escaped too: a quote in a URL would end the attribute.
function link(url, label) {
    return "<a href=\"" + escapeHtml(url) + "\">" + escapeHtml(label) + "</a>";
}

const SECONDS_PER_DAY = 86400;
const BYTES_PER_GIB = 1073741824;

function formatDate(seconds) {
    return seconds ? new Date(seconds * 1000).toLocaleString(Qt.locale(), QtQml.Locale.ShortFormat) : "";
}

function ageInDays(seconds) {
    return Math.floor((Date.now() / 1000 - seconds) / SECONDS_PER_DAY);
}

function dateWithAge(seconds) {
    if (!seconds)
        return "";

    const days = ageInDays(seconds);
    const date = new Date(seconds * 1000).toLocaleDateString(Qt.locale(), QtQml.Locale.ShortFormat);

    if (days < 1)
        return qsTr("%1 (today)").arg(date);

    return days === 1 ? qsTr("%1 (yesterday)").arg(date) : qsTr("%1 (%2 days ago)").arg(date).arg(days);
}

function handbookUrl() {
    return "https://dr460nf1r3.github.io/drakeflake/";
}

function guideLink(link, currentFile) {
    const match = /^([A-Za-z0-9_-]+\.md)?(?:#([A-Za-z0-9_-]+))?$/.exec(link);

    if (!match || (!match[1] && !match[2]))
        return null;

    return {
        file: match[1] || currentFile,
        anchor: match[2] || ""
    };
}

function showDetails(app, section, flag, component, properties) {
    if (app.section !== section)
        app.showSection(section);

    const top = app.pageStack.items[app.pageStack.depth - 1];

    if (top && top[flag]) {
        for (const key in properties)
            top[key] = properties[key];
        app.pageStack.currentIndex = app.pageStack.depth - 1;
    } else {
        app.pageStack.push(app.createPage(component, properties));
    }
}

function showGuide(app, component, file, anchor) {
    if (app.section !== "docs")
        app.openSection("docs");

    app.sectionPages.docs.currentFile = file;

    if (!app.sectionPages.guide)
        app.sectionPages.guide = app.createPage(component);

    // The blocks are built before the push, so the fade shows the whole page.
    app.sectionPages.guide.open(file, anchor);

    if (app.pageStack.items[app.pageStack.depth - 1] !== app.sectionPages.guide)
        app.pageStack.push(app.sectionPages.guide);

    app.pageStack.currentIndex = app.pageStack.depth - 1;
}

function showHelp(app, section) {
    const link = guideLink(Sections.helpTopic(section) || "introduction.md", "");

    app.showDoc(link.file, link.anchor);
}

// Qt maps Ctrl to the Command key on macOS.
function targetPickerShortcut() {
    return "Ctrl+Shift+T";
}

function targetShortcut(index) {
    return index < 9 ? "Ctrl+Alt+" + (index + 1) : "";
}

function goBack(pageStack) {
    if (pageStack.depth > 1)
        pageStack.pop();
}

function focusSearch(page) {
    if (page && typeof page.focusSearch === "function")
        page.focusSearch();
}

// Review comes first, so an accidental keypress cannot rebuild the machine.
function applyPrimary(app) {
    app.showSection("changes");
    const page = app.sectionPages.changes;

    if (page && typeof page.applyPrimary === "function")
        page.applyPrimary();
}

function shortRev(rev) {
    return rev ? rev.slice(0, 12) : "";
}

// The root folder is "/", so joining it with "/" would give "//".
function trimSlash(folder) {
    return folder.replace(/\/+$/, "");
}

function count(n) {
    return n.toLocaleString(Qt.locale(), "f", 0);
}

function matches(n) {
    return n === 1 ? qsTr("1 match") : qsTr("%1 matches").arg(count(n));
}

function matchingOptions(n) {
    return n === 1 ? qsTr("1 matching option") : qsTr("%1 matching options").arg(count(n));
}

function size(bytes) {
    return Qt.locale().formattedDataSize(bytes, 1);
}

function duration(seconds) {
    if (seconds < 60)
        return qsTr("%1 s").arg(seconds);

    const minutes = Math.round(seconds / 60);

    return minutes < 60 ? qsTr("%1 min").arg(minutes) : qsTr("%1 h %2 min").arg(Math.floor(minutes / 60)).arg(minutes % 60);
}

function gib(bytes) {
    return qsTr("%1 GiB").arg(((bytes || 0) / BYTES_PER_GIB).toLocaleString(Qt.locale(), "f", 1));
}

// The longest match wins, so "Catppuccin-Mocha-Mauve" finds "Catppuccin Mocha" and no shorter name in it.
function matchingHighlightTheme(desktop, themes) {
    const key = desktop.toLowerCase().replace(/[^a-z0-9]/g, "");
    let best = "";
    let bestLength = 0;

    for (const theme of themes) {
        const name = theme.name.toLowerCase().replace(/[^a-z0-9]/g, "");

        if (name.length > bestLength && key.indexOf(name) >= 0) {
            best = theme.name;
            bestLength = name.length;
        }
    }

    return best;
}

// One rule set for the Edit menu and the context menu of text fields.
function canEditText(target, name) {
    if (!target || typeof target[name] !== "function")
        return false;

    switch (name) {
    case "undo":
        return target.canUndo === true;
    case "redo":
        return target.canRedo === true;
    case "cut":
        return target.readOnly !== true && target.selectedText !== "";
    case "copy":
        return target.selectedText !== "";
    case "paste":
        return target.canPaste === true;
    default:
        return true;
    }
}
