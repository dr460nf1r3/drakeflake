import QtQuick

import "../../components"

ViewTabs {
    id: bar

    required property var app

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

    onPicked: name => bar.app.showSection(name)
}
