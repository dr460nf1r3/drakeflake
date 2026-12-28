.pragma library
.import QtQml as QtQml
.import "markdown.js" as Markdown
.import "sections.js" as Sections

// For free text in place of chained arg() calls, which also fill a "%1" inside of a value that was just inserted.
// `arguments`, because qmlformat drops the comma before a rest parameter.
function fill(text) {
    return text.replace(/%([1-9])/g, (marker, number) => number < arguments.length ? arguments[number] : marker);
}

// A spin box shows a unit or a word in its field, so typed text may carry it too.
function leadingNumber(text, fallback) {
    const digits = text.match(/\d+/);
    return digits ? parseInt(digits[0], 10) : fallback;
}

function hostLabel(host) {
    return host.kind === "home" ? qsTr("%1 (Home Manager)").arg(host.name) : host.name;
}

// One name can stand for a system and for a home.
function hostKey(host) {
    return host.kind + ":" + host.name;
}

// The first one with the name, unless the kind is known.
function currentHostKey(hosts, name, kind) {
    const host = hosts.find(host => host.name === name && host.kind === kind) ?? hosts.find(host => host.name === name);
    return host ? hostKey(host) : "";
}

function checksClear(changes) {
    return changes.checks_pending === 0 && changes.checks_failed === 0;
}

function canApply(app) {
    return app.changeModel.ready && app.systemModel.target_ready && !app.systemModel.running && checksClear(app.changeModel);
}

function changeKey(kind, name, specialisation) {
    const key = kind + ":" + name;
    return specialisation ? "specialisation:" + specialisation + ":" + key : key;
}

// NixOS docs use MyST roles ({option}`x`) that Qt's Markdown does not know.
function docText(markdown) {
    return Markdown.escapeRawHtml(guideText(markdown));
}

// The app's own guide is trusted, so its inline HTML (<kbd>, <em>) is rendered. Flake text goes through docText.
function guideText(markdown) {
    if (!markdown)
        return "";

    // Qt would fetch a remote image of any flake input's documentation as soon as it is shown.
    return markdown.replace(/!\[([^\]]*)\](\([^)]*\)|\[[^\]]*\])?/g, "$1").replace(/\{(option|var|env|command|file|manpage|code)\}`([^`]*)`/g, "`$2`").replace(/\[\]\(#(?:opt-)?([^)\s]+)\)/g, "`$1`").replace(/:::\s*\{\.(\w+)\}/g, "**$1:**").replace(/^:::\s*$/gm, "");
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
        // drakeflake-lint: allow(no-bare-component) This is the wrapper.
        Qt.openUrlExternally(target);
    else
        console.warn("not opening a link that is not http(s):", unescapeHtml(url));
}

// A long name breaks behind a dot, and inside of a word only when that is not enough.
function breakable(name) {
    return name.replace(/\./g, ".\u200b");
}

function escapeHtml(text) {
    return String(text).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
}

// Tooltips and InlineMessages guess rich text from the first tag, so the span forces it and flake text stays escaped.
function richText(text) {
    return "<span>" + escapeHtml(text) + "</span>";
}

// Rich text joins the lines of a plain one.
function richLines(lines) {
    return "<span>" + lines.map(escapeHtml).join("<br>") + "</span>";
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
const FIRST_ZIP_DAY = Date.UTC(1980, 0, 1) / 1000;
const BYTES_PER_GIB = 1073741824;

function formatDate(seconds) {
    return seconds ? new Date(seconds * 1000).toLocaleString(Qt.locale(), QtQml.Locale.ShortFormat) : "";
}

// Sources without a date carry the first day that a zip file can hold.
function hasDate(seconds) {
    return seconds > FIRST_ZIP_DAY + SECONDS_PER_DAY;
}

function ageInDays(seconds) {
    return Math.floor((Date.now() / 1000 - seconds) / SECONDS_PER_DAY);
}

// Rounded, because a day with a clock change has 23 or 25 hours.
function calendarDays(from, to) {
    const midnight = date => new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime();
    return Math.round((midnight(to) - midnight(from)) / 1000 / SECONDS_PER_DAY);
}

function dateWithAge(seconds) {
    if (!hasDate(seconds))
        return "";

    const then = new Date(seconds * 1000);
    const days = calendarDays(then, new Date());
    const date = then.toLocaleDateString(Qt.locale(), QtQml.Locale.ShortFormat);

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

function homeUserOf(app, name) {
    return app.systemModel.home_users.find(user => name.startsWith("home-manager.users." + user + ".")) ?? "";
}

// The Home Manager pages hold the options of one user at a time.
function showOptionOf(app, name) {
    const user = homeUserOf(app, name);

    if (user !== "")
        app.systemModel.select_home_user(user);

    app.showOption(name, name.startsWith("home-manager.users.") ? app.homeModel : null);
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
        push(app.pageStack, app.createPage(component, properties));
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
        push(app.pageStack, app.sectionPages.guide);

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

// One by one, as Kirigami logs a TypeError when pop(page) closes three pages or more.
function popTo(pageStack, page) {
    while (pageStack.depth > 1 && pageStack.items[pageStack.depth - 1] !== page)
        pageStack.pop();
}

// Kirigami keeps the first column in view when the column before the new page was scrolled to earlier. The step back undoes that.
function push(pageStack, page) {
    pageStack.push(page);
    pageStack.currentIndex = Math.max(0, pageStack.depth - 2);
    pageStack.currentIndex = pageStack.depth - 1;
}

function popToFirst(pageStack) {
    popTo(pageStack, pageStack.items[0]);
}

// Tab in a list goes on in the option that it opened, past the toolbars.
function tabIntoOption(event, pageStack) {
    const details = pageStack.items[pageStack.depth - 1];
    event.accepted = details?.isOptionDetails === true && details.editable;

    if (event.accepted)
        details.focusEditor();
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

function matchingOptions(n, isAnyWord) {
    if (isAnyWord)
        return n === 1 ? qsTr("Nothing matches every word. 1 option matches some of them") : qsTr("Nothing matches every word. %1 options match some of them").arg(count(n));

    return n === 1 ? qsTr("1 matching option") : qsTr("%1 matching options").arg(count(n));
}

function nodesToCheck(n) {
    return n === 1 ? qsTr("1 node needs a look") : qsTr("%1 nodes need a look").arg(count(n));
}

// The environment can load another flake than the target that is chosen in the settings.
function isLoadedTarget(target, system) {
    return target.active && trimSlash(target.flake) === trimSlash(system.flake) && (target.host === "" || target.host === system.host);
}

// Why a list without a search is shorter than the number of options.
function countedOptions(options, filtered) {
    const matching = matchingOptions(options.total, options.any_word);
    const hidden = options.size - options.total;

    if (filtered || hidden <= 0)
        return matching;

    return hidden === 1 ? qsTr("%1, 1 template hidden").arg(matching) : qsTr("%1, %2 templates hidden").arg(matching).arg(count(hidden));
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

// A long type would fill the row.
function typeText(typeName) {
    return typeName.length > 40 ? typeName.slice(0, 39).trim() + "…" : typeName;
}
