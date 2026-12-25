pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

ColumnLayout {
    id: unused

    required property var file
    required property bool canDeclare
    readonly property bool whole: !unused.file.has_keys

    signal declareRequested(var keys)

    spacing: Kirigami.Units.smallSpacing

    RowLayout {
        Layout.fillWidth: true

        Controls.Label {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: unused.whole ? qsTr("The file is not used by this system.") : qsTr("Not used by this system:")
            opacity: 0.75
        }

        LabelButton {
            objectName: "declareAll"
            visible: unused.canDeclare && (unused.whole || unused.file.unused.length > 1)
            text: unused.whole ? qsTr("Declare File…") : qsTr("Declare All…")
            icon.name: "list-add"

            onClicked: unused.declareRequested(unused.whole ? [] : unused.file.unused)
        }
    }

    Repeater {
        model: unused.whole ? [] : unused.file.unused

        delegate: RowLayout {
            id: row

            required property string modelData

            Layout.fillWidth: true

            Controls.Label {
                Layout.fillWidth: true
                textFormat: Text.PlainText
                text: row.modelData
                elide: Text.ElideMiddle
                font.family: Kirigami.Theme.fixedWidthFont.family
            }

            LabelButton {
                objectName: "declareKey"
                visible: unused.canDeclare
                text: qsTr("Declare…")
                icon.name: "list-add"
                Accessible.name: qsTr("Declare %1").arg(row.modelData)

                onClicked: unused.declareRequested([row.modelData])
            }
        }
    }
}
