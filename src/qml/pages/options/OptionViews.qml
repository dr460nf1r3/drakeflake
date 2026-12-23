pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

RowLayout {
    id: views

    required property var app
    required property string current

    spacing: Kirigami.Units.smallSpacing

    Repeater {
        model: [
            {
                section: "options",
                title: qsTr("List"),
                icon: "view-list-details"
            },
            {
                section: "tree",
                title: qsTr("Tree"),
                icon: "view-list-tree"
            },
            {
                section: "configured",
                title: qsTr("Configured"),
                icon: "dialog-ok"
            }
        ]

        delegate: Controls.Button {
            id: view

            required property var modelData

            Layout.fillWidth: true
            Layout.preferredWidth: 1
            text: view.modelData.title
            icon.name: view.modelData.icon
            highlighted: view.modelData.section === views.current
            Accessible.role: Accessible.PageTab
            Accessible.selected: view.highlighted

            onClicked: views.app.showSection(view.modelData.section)
        }
    }
}
