import QtQuick

// Stands for `hardwareModel` without any facts.
FakeModel {
    property bool loading: false
    property string error: ""
    property var facts: null
    property var signs: []
    property var findings: []

    function load(): void {
    }

    of: "HardwareModel"
}
