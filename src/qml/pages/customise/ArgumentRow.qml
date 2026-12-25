pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

Controls.Control {
    id: row

    required property string name
    required property string kind
    required property bool guessed
    required property string note
    required property string current
    required property bool computed
    required property bool changed
    required property string value
    required property string related
    readonly property bool gone: row.kind === "gone"

    signal switched(bool on)
    signal reset
    signal editRequested

    width: ListView.view ? ListView.view.width : implicitWidth
    padding: Kirigami.Units.largeSpacing

    background: Item {
        Kirigami.Separator {
            anchors {
                left: parent.left
                right: parent.right
                bottom: parent.bottom
            }
        }
    }
    contentItem: RowLayout {
        spacing: Kirigami.Units.largeSpacing

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 0

            Controls.Label {
                Layout.fillWidth: true
                textFormat: Text.PlainText
                wrapMode: Text.WrapAnywhere
                text: row.name
                font.family: Kirigami.Theme.fixedWidthFont.family
                font.bold: true
            }

            Controls.Label {
                Layout.fillWidth: true
                visible: text.length > 0
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                opacity: 0.75
                maximumLineCount: 3
                elide: Text.ElideRight
                text: row.note
            }

            Controls.Label {
                Layout.fillWidth: true
                textFormat: Text.PlainText
                wrapMode: Text.WrapAnywhere
                font: Kirigami.Theme.smallFont
                opacity: 0.75
                text: {
                    if (row.gone)
                        return qsTr("This nixpkgs has no such argument. Remove the change.");

                    if (row.current.length === 0)
                        return qsTr("Set by nixpkgs");

                    return row.computed ? qsTr("nixpkgs decides with: %1").arg(row.current) : qsTr("nixpkgs uses: %1").arg(row.current);
                }
            }

            Controls.Label {
                Layout.fillWidth: true
                visible: row.related.length > 0
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                font: Kirigami.Theme.smallFont
                color: Kirigami.Theme.linkColor
                text: qsTr("Belongs to: %1").arg(row.related)
            }

            Controls.Label {
                Layout.fillWidth: true
                visible: row.changed
                textFormat: Text.PlainText
                wrapMode: Text.WrapAnywhere
                font.bold: true
                text: qsTr("You use: %1").arg(row.value)
            }
        }

        Tag {
            objectName: "argumentGuess"
            visible: row.guessed
            text: qsTr("guessed kind")
        }

        FilterPicker {
            objectName: "argumentSwitch"
            Layout.preferredWidth: Kirigami.Units.gridUnit * 8
            visible: row.kind === "switch" && (!row.changed || row.value === "true" || row.value === "false")
            purpose: row.name
            options: [
                {
                    label: qsTr("Default"),
                    value: ""
                },
                {
                    label: qsTr("On"),
                    value: "true"
                },
                {
                    label: qsTr("Off"),
                    value: "false"
                }
            ]
            currentValue: row.changed ? row.value : ""

            onPicked: value => {
                if (value === "")
                    row.reset();
                else
                    row.switched(value === "true");
            }
        }

        LabelButton {
            objectName: "argumentEdit"
            visible: !row.gone && row.kind !== "switch"
            text: qsTr("Change…")
            Accessible.name: qsTr("Change %1").arg(row.name)
            icon.name: "document-edit"

            onClicked: row.editRequested()
        }

        IconButton {
            visible: row.changed
            text: qsTr("Back to the default")
            icon.name: "edit-undo"

            onClicked: row.reset()
        }
    }
}
