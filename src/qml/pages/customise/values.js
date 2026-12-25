.pragma library

const labels = {
    package: () => qsTr("Another package"),
    packages: () => qsTr("Packages"),
    text: () => qsTr("Text"),
    texts: () => qsTr("Texts"),
    number: () => qsTr("Number"),
    nothing: () => qsTr("Nothing (null)"),
    expression: () => qsTr("Nix expression")
};

const offered = {
    package: ["package"],
    text: ["text"],
    number: ["number"],
    list: ["packages", "texts"]
};

function kinds(info) {
    const names = (offered[info?.kind] ?? []).concat(info?.nullable ? ["nothing"] : [], ["expression"]);

    return names.map(name => ({
                label: labels[name](),
                value: name
            }));
}

function start(info) {
    if (!info.draft)
        return {
            kind: kinds(info)[0].value,
            input: ""
        };

    // Rust writes the kind without a value as a plain name.
    if (typeof info.draft === "string")
        return {
            kind: info.draft,
            input: ""
        };

    const kind = Object.keys(info.draft)[0];
    const value = info.draft[kind];

    return {
        kind: kind,
        input: Array.isArray(value) ? value.join("\n") : String(value)
    };
}

function parse(kind, input) {
    switch (kind) {
    case "nothing":
        return null;
    case "number":
        return Number(input.trim());
    case "package":
        return input.trim().replace(/^pkgs\./, "");
    case "packages":
    case "texts":
        return input.split("\n").map(line => line.trim()).filter(line => line.length > 0);
    default:
        return input;
    }
}
