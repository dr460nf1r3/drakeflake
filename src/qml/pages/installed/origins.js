.pragma library

function text(reason) {
    switch (reason.origin) {
    case "system-packages":
        return qsTr("Through environment.systemPackages, set by you or by a module");
    case "home-packages":
        return qsTr("Through home.packages of Home Manager, set by you or by a module");
    case "user-packages":
        return qsTr("Through the packages of a user (users.users.<name>.packages)");
    case "firmware":
        return qsTr("Through hardware.firmware");
    case "unit":
        return qsTr("Through the systemd unit %1").arg(reason.unit);
    case "profile":
        return qsTr("Through your user profile (nix profile or nix-env)");
    default:
        return qsTr("Through the system itself, set by a module");
    }
}
