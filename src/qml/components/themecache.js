.pragma library

// Every code block has its own highlighter, so each theme file is read and parsed once per run.
const read = {};
const waiting = {};

function parse(text) {
    const theme = JSON.parse(text);
    const styles = theme["text-styles"] || {};
    const editor = theme["editor-colors"] || {};

    // Array, not rest parameters: qmlformat breaks those.
    const style = names => {
        for (const key of names) {
            if (styles[key] && styles[key]["text-color"])
                return styles[key]["text-color"];
        }
        return "";
    };
    const normal = style(["Normal"]);

    if (!editor.BackgroundColor || !normal)
        return null;

    return {
        background: editor.BackgroundColor,
        text: normal,
        ansi: [style(["Comment"]) || normal, style(["Error", "Alert"]) || normal, style(["String"]) || normal, style(["Warning", "DecVal"]) || normal, style(["Function", "Keyword"]) || normal, style(["ControlFlow", "Keyword"]) || normal, style(["DataType", "Import"]) || normal, normal]
    };
}

function fileName(name) {
    return name.toLowerCase().replace(/\s+/g, "-") + ".theme";
}

function finish(name, colors) {
    read[name] = colors;
    const callbacks = waiting[name] || [];
    delete waiting[name];

    for (const done of callbacks)
        done(colors);
}

function colors(name, file, done) {
    if (name in read) {
        done(read[name]);
        return;
    }

    if (waiting[name]) {
        waiting[name].push(done);
        return;
    }

    waiting[name] = [done];
    const request = new XMLHttpRequest();

    request.onreadystatechange = () => {
        if (request.readyState !== XMLHttpRequest.DONE)
            return;

        let parsed = null;
        try {
            parsed = parse(request.responseText);
        } catch (error) {
            console.warn("theme colours not read:", name, error);
        }
        finish(name, parsed);
    };
    request.open("GET", file || "qrc:/org.kde.syntax-highlighting/themes/" + fileName(name));
    request.send();
}

let nixChecked = false;

function firstNixCheck() {
    const first = !nixChecked;
    nixChecked = true;
    return first;
}
