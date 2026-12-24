.pragma library

// Every code block has its own highlighter, so each theme file is read and parsed once per run.
const read = {};
const waiting = {};

// Degrees on the colour wheel. Programs print these three for their meaning.
const RED = [330, 380];
const YELLOW = [20, 70];
const GREEN = [70, 170];

function within(color, hues) {
    const hue = Qt.color(color).hslHue * 360;
    return hue >= 0 && ((hue >= hues[0] && hue <= hues[1]) || hue + 360 <= hues[1]);
}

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

    // Strings are red in the Breeze themes. An empty entry leaves the choice to the Console.
    const signal = (names, hues) => style(names.filter(key => within(style([key]) || "white", hues)));
    const normal = style(["Normal"]);

    if (!editor.BackgroundColor || !normal)
        return null;

    return {
        background: editor.BackgroundColor,
        text: normal,
        ansi: [style(["Comment"]) || normal, signal(["Error", "Alert"], RED), signal(["String"], GREEN), signal(["Warning", "DecVal"], YELLOW), style(["Function", "Keyword"]) || normal, style(["ControlFlow", "Keyword"]) || normal, style(["DataType", "Import"]) || normal, normal]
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
