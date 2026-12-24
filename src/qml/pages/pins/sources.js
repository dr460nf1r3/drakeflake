.pragma library
.import "../../main/helpers.js" as Helpers

const other = "other";

// The label of the source a package is taken from. Empty for the nixpkgs of the system.
function labelOf(sources, attr) {
    const found = sources.find(source => source.packages.some(entry => entry.name === attr));
    return found ? found.label : "";
}

function packagesFrom(sources, key) {
    const found = sources.find(source => source.key === key);
    return found ? found.packages.map(entry => entry.name) : [];
}

// A release appears at the end of May and of November.
function stableChannel(date, darwin) {
    const month = date.getMonth();
    const year = date.getFullYear() % 100;
    const release = month >= 11 ? year + ".11" : month >= 5 ? year + ".05" : (year - 1) + ".11";
    return darwin ? "nixpkgs-" + release + "-darwin" : "nixos-" + release;
}

function choices(date, darwin) {
    const channel = (name, hint) => ({
                value: "channel:" + name,
                label: name,
                hint: hint
            });

    const stable = channel(stableChannel(date, darwin), qsTranslate("PinSheet", "Stable release"));
    const small = channel("nixpkgs-unstable", qsTranslate("PinSheet", "Newest packages, tested less"));
    const master = channel("master", qsTranslate("PinSheet", "Not tested and often not in the binary cache"));
    const free = {
        value: other,
        label: qsTranslate("PinSheet", "Another channel or revision")
    };

    return (darwin ? [small, stable] : [channel("nixos-unstable", qsTranslate("PinSheet", "Newest tested packages")), small, stable]).concat([master, free]);
}

function isRevision(text) {
    return /^[0-9a-f]{40}$/i.test(text.trim());
}

function keyOf(choice, text) {
    if (choice !== other)
        return choice;

    const name = text.trim();
    return isRevision(name) ? "revision:" + name.toLowerCase() : name.length > 0 ? "channel:" + name : "";
}

function revision(source) {
    const linked = Helpers.link(source.url, Helpers.shortRev(source.rev));
    const date = Helpers.escapeHtml(Helpers.dateWithAge(source.date));
    return date.length > 0 ? Helpers.fill(qsTranslate("PinnedSourceRow", "Pinned at %1 · %2"), linked, date) : qsTranslate("PinnedSourceRow", "Pinned at %1").arg(linked);
}
