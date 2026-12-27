import QtQuick

import "../../components"

ViewTabs {
    id: bar

    required property var app

    objectName: "homeViews"
    views: [
        {
            name: "home",
            title: qsTr("List"),
            icon: "view-list-details"
        },
        {
            name: "hometree",
            title: qsTr("Tree"),
            icon: "view-list-tree"
        }
    ]

    onPicked: name => bar.app.showSection(name)
}
