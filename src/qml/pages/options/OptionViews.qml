import QtQuick

import "../../components"

ViewTabs {
    id: bar

    required property var app
    // The Tree also shows Home Manager, which has a list of its own.
    property string listSection: "options"

    views: [
        {
            name: "options",
            title: qsTr("List"),
            icon: "view-list-details"
        },
        {
            name: "tree",
            title: qsTr("Tree"),
            icon: "view-list-tree"
        },
        {
            name: "configured",
            title: qsTr("Configured"),
            icon: "dialog-ok"
        }
    ]

    onPicked: name => bar.app.showSection(name === "options" ? bar.listSection : name)
}
