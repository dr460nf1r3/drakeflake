pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

RowLayout {
    id: tabs

    // Each view has a `name`, a `title` and an `icon`.
    required property var views
    required property string current

    signal picked(string name)

    spacing: Kirigami.Units.smallSpacing

    Repeater {
        model: tabs.views

        delegate: Controls.Button {
            id: tab

            required property var modelData

            Layout.fillWidth: true
            Layout.preferredWidth: 1
            text: tab.modelData.title
            icon.name: tab.modelData.icon
            highlighted: tab.modelData.name === tabs.current
            Accessible.role: Accessible.PageTab
            Accessible.selected: tab.highlighted

            onClicked: tabs.picked(tab.modelData.name)
        }
    }
}
