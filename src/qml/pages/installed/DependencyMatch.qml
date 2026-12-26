pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

Controls.ItemDelegate {
    id: match

    required property var modelData

    width: ListView.view ? ListView.view.width : implicitWidth
    Accessible.name: match.modelData.name + " " + match.modelData.version
    Controls.ToolTip.visible: match.hovered
    Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
    Controls.ToolTip.text: Helpers.richText(match.modelData.path)

    background: SelectionBackground {
        hovered: match.hovered
        focused: match.activeFocus
    }
    contentItem: RowLayout {
        spacing: Kirigami.Units.largeSpacing

        DependencyName {
            Layout.fillWidth: true
            name: match.modelData.name
            version: match.modelData.version
            output: match.modelData.output
        }

        SizeColumns {
            freed: match.modelData.freed
            system: match.modelData.system
        }
    }

    Keys.onReturnPressed: match.clicked()
    Keys.onEnterPressed: match.clicked()
}
