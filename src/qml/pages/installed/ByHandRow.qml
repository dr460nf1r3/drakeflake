pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

Controls.Control {
    id: row

    required property var modelData
    required property var changes
    required property var packages
    required property bool busy
    readonly property string pkgState: {
        void row.changes.revision;
        return row.changes.package_state(row.modelData.attr);
    }
    readonly property bool known: {
        void row.packages.revision;
        return row.packages.is_known(row.modelData.attr);
    }

    signal addRequested
    signal removeRequested
    signal detailsRequested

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

            Controls.Label {
                objectName: "byHandName"
                Layout.fillWidth: true
                textFormat: Text.PlainText
                elide: Text.ElideRight
                text: row.modelData.name + " " + row.modelData.version
                font.bold: true
            }

            Tag {
                objectName: "byHandState"
                visible: row.pkgState !== ""
                tone: row.pkgState === "managed" ? "positive" : row.pkgState === "remove" ? "warning" : "info"
                text: row.pkgState === "managed" ? qsTr("in the configuration") : row.pkgState === "remove" ? qsTr("staged for removal") : qsTr("staged")
            }
        }

        Controls.Label {
            objectName: "byHandUnknown"
            Layout.fillWidth: true
            visible: !row.known
            opacity: 0.75
            wrapMode: Text.Wrap
            textFormat: Text.PlainText
            text: qsTr("nixpkgs has no package %1, so it cannot be added from here.").arg(row.modelData.attr)
        }

        Flow {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            LabelButton {
                objectName: "byHandAdd"
                visible: row.known && row.pkgState === ""
                text: qsTr("Add to Configuration")
                icon.name: "list-add"

                onClicked: row.addRequested()
            }

            LabelButton {
                objectName: "byHandDetails"
                visible: row.known
                text: qsTr("Details")
                icon.name: "view-list-details"

                onClicked: row.detailsRequested()
            }

            LabelButton {
                id: removeButton

                objectName: "byHandRemove"
                text: qsTr("Remove From Profile")
                icon.name: "edit-delete"
                enabled: !row.busy
                Controls.ToolTip.visible: removeButton.hovered || removeButton.visualFocus
                Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
                Controls.ToolTip.text: qsTr("Only the copy in your profile. The configuration stays as it is.")

                onClicked: row.removeRequested()
            }
        }
    }
}
