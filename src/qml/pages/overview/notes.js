.pragma library

// What a tile says about a section that has no number to show.
function of(section) {
    switch (section) {
    case "cleanup":
        return qsTr("Free disk space");
    case "services":
        return qsTr("What runs and what failed");
    case "installed":
        return qsTr("What the system is made of");
    case "vulnerabilities":
        return qsTr("Known security problems");
    case "checkup":
        return qsTr("Leftovers in your flake");
    case "devshells":
        return qsTr("Tools for one project");
    case "secrets":
        return qsTr("Files encrypted with sops");
    case "impermanence":
        return qsTr("What survives a reboot");
    case "history":
        return qsTr("Earlier saved settings");
    case "log":
        return qsTr("Output of what the app runs");
    case "settings":
        return qsTr("Flake, app and notifications");
    case "docs":
        return qsTr("How everything works");
    case "about":
        return qsTr("Version, license and links");
    default:
        return "";
    }
}
