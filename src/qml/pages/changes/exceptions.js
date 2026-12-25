.pragma library

// The packages nixpkgs may build although they are unfree or insecure. Rust owns the names of the kinds.
function isException(kind) {
    return kind === "unfree" || kind === "every-unfree" || kind === "unfree-list" || kind === "insecure";
}

function nameOf(kind, name) {
    switch (kind) {
    case "unfree":
        return qsTr("unfree %1").arg(name);
    case "every-unfree":
        return qsTr("all unfree packages");
    case "unfree-list":
        return qsTr("list of allowed unfree packages");
    case "insecure":
        return qsTr("insecure %1").arg(name);
    default:
        return name;
    }
}
