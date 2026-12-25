import QtQuick

QtObject {
    property bool loading: false
    property bool loaded: true
    property bool enabled: true
    property bool is_here: true
    property string error: ""
    property string local_error: ""
    property var rows: []
    property var keys: []
    property var known: [
        {
            name: "nix-community",
            address: "https://nix-community.cachix.org",
            key: "nix-community.cachix.org-1:key="
        }
    ]
    property bool looking: false
    property var cachix: null
    property string cachix_error: ""
    property bool asking: false
    property var holders: null
}
