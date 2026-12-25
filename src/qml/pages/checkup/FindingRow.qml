pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

Controls.Control {
    id: row

    required property var modelData
    required property bool canFix
    readonly property string refusal: row.modelData.kind === "useless" ? row.modelData.other.refusal : ""

    signal fixRequested
    signal placeRequested

    function uselessText(): string {
        const other = row.modelData.other;

        switch (other.reason) {
        case "twice":
            return Helpers.fill(qsTr("%1 is the same without this setting, because of %2."), row.modelData.text, other.files);
        case "overridden":
            return Helpers.fill(qsTr("%1 is overridden by %2."), row.modelData.text, other.files);
        default:
            return Helpers.fill(qsTr("%1 has this value by default."), row.modelData.text);
        }
    }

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
    contentItem: ColumnLayout {
        spacing: Kirigami.Units.smallSpacing

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            Tag {
                objectName: "findingKind"
                Layout.alignment: Qt.AlignTop
                tone: row.modelData.kind === "dead" || row.modelData.kind === "lint" ? "info" : "warning"
                text: {
                    switch (row.modelData.kind) {
                    case "unused":
                        return qsTr("unused input");
                    case "copy":
                        return qsTr("second copy");
                    case "package":
                        return qsTr("repeated package");
                    case "dead":
                        return qsTr("dead code");
                    case "useless":
                        return qsTr("no effect");
                    default:
                        return qsTr("improvement");
                    }
                }
            }

            Controls.Label {
                objectName: "findingText"
                Layout.fillWidth: true
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                text: {
                    switch (row.modelData.kind) {
                    case "unused":
                        return qsTr("Nothing uses the input %1.").arg(row.modelData.text);
                    case "copy":
                        return qsTr("%1 is another copy of an input you have.").arg(row.modelData.text);
                    case "package":
                        return Helpers.fill(qsTr("%1 is already listed in %2, line %3."), row.modelData.text, row.modelData.other.file, row.modelData.other.line);
                    case "useless":
                        return row.uselessText();
                    default:
                        return row.modelData.text;
                    }
                }
            }
        }

        Controls.Label {
            readonly property string comment: row.modelData.kind === "useless" ? row.modelData.other.comment : ""

            objectName: "findingComment"
            Layout.fillWidth: true
            visible: comment.length > 0 || row.refusal.length > 0
            wrapMode: Text.Wrap
            opacity: 0.75
            font: Kirigami.Theme.smallFont
            textFormat: Text.PlainText
            text: {
                if (row.refusal.length > 0)
                    return row.refusal;

                return comment === "goes" ? qsTr("The comment on its line goes with it.") : qsTr("The comment above it stays.");
            }
        }

        Flow {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            LabelButton {
                objectName: "findingFix"
                visible: row.modelData.fixable || row.refusal.length > 0
                enabled: row.canFix && row.modelData.fixable
                text: row.modelData.kind === "dead" ? qsTr("Fix This File…") : qsTr("Fix…")
                icon.name: "tools-wizard"

                onClicked: row.fixRequested()
            }

            LabelButton {
                objectName: "findingPlace"
                text: Helpers.fill(qsTr("%1, line %2"), row.modelData.file, row.modelData.line)
                icon.name: "document-edit"

                onClicked: row.placeRequested()
            }
        }
    }
}
