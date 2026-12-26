.pragma library
.import "helpers.js" as Helpers

const MOST = 3;

function title(hit) {
    return hit.label.length > 0 ? hit.label : hit.title;
}

function reason(hit) {
    const words = hit.words.join(", ");
    return hit.label.length > 0 ? Helpers.fill(qsTr("%1 · found by %2"), hit.title, words) : Helpers.fill(qsTr("Found by %1"), words);
}

// Whoever types a name with a dot knows it.
function isFolded(query) {
    return query.includes(".");
}

function foldedText(count) {
    return count === 1 ? qsTr("Show 1 Hit by Task") : qsTr("Show %1 Hits by Task").arg(count);
}

// The one place that knows where a hit leads. `options` is the model that found it.
function open(app, options, hit) {
    app.showOption(hit.target, options);
}
