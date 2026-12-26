pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "origins.js" as Origins

Controls.ItemDelegate {
    id: row

    required property int index
    required property string path
    required property string name
    required property string version
    required property string output
    required property real size
    required property real freed
    required property bool system
    required property int depth
    required property bool open
    required property int next
    required property bool again
    required property string origin
    required property string unit
    required property string evidence
    required property string evidence_text
    // What `uses` answers for the row in use.
    property var uses: null
    property bool removable: false
    property bool known: false
    property bool busy: false
    readonly property bool isRest: row.path.length === 0
    readonly property bool current: ListView.isCurrentItem

    signal openToggled
    signal startRequested
    signal firstRequested
    signal evidenceRequested
    signal evidenceCancelled
    signal copyRequested
    signal optionRequested
    signal removeRequested
    signal detailsRequested
    signal logRequested

    function setOpen(open: bool, event: var): void {
        event.accepted = !row.isRest && row.next > 0 && row.open !== open;

        if (event.accepted)
            row.openToggled();
    }

    width: ListView.view ? ListView.view.width : implicitWidth
    leftPadding: Kirigami.Units.largeSpacing + (ListView.view ? Math.min(row.depth * Kirigami.Units.gridUnit, ListView.view.width / 2) : row.depth * Kirigami.Units.gridUnit)
    Accessible.role: Accessible.TreeItem
    Accessible.name: row.isRest ? restLabel.text : row.name + " " + row.version
    Accessible.description: row.next === 0 || row.isRest ? "" : row.open ? qsTr("Expanded") : qsTr("Collapsed")
    Controls.ToolTip.visible: row.hovered && !row.isRest
    Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
    Controls.ToolTip.text: Helpers.richText(row.path)

    background: SelectionBackground {
        selected: row.current && !row.isRest
        hovered: row.hovered
        focused: row.visualFocus
    }
    contentItem: ColumnLayout {
        spacing: Kirigami.Units.smallSpacing

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            Kirigami.Icon {
                Layout.preferredWidth: Kirigami.Units.iconSizes.small
                Layout.preferredHeight: Kirigami.Units.iconSizes.small
                opacity: row.next > 0 || row.isRest ? 0.6 : 0
                source: row.open || row.isRest ? "go-down" : "go-next"
            }

            Controls.Label {
                id: restLabel

                objectName: "dependencyRest"
                Layout.fillWidth: true
                visible: row.isRest
                text: row.next === 1 ? qsTr("Show 1 More") : qsTr("Show More (%1 Left)").arg(Helpers.count(row.next))
            }

            DependencyName {
                Layout.fillWidth: true
                visible: !row.isRest
                name: row.name
                version: row.version
                output: row.output

                Tag {
                    objectName: "dependencyAgain"
                    visible: row.again
                    text: qsTr("shown above")
                }

                Tag {
                    objectName: "systemTag"
                    visible: row.system
                    text: qsTr("the system itself")
                }
            }

            SizeColumns {
                visible: !row.isRest
                size: row.size
                freed: row.freed
                system: row.system
                wide: row.width > Kirigami.Units.gridUnit * 32
            }
        }

        Controls.Label {
            objectName: "dependencyOrigin"
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.iconSizes.small + Kirigami.Units.largeSpacing
            visible: row.origin.length > 0
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            opacity: 0.75
            text: row.origin.length > 0 ? Origins.text(row) : ""
        }

        // Only the row in use has them, as each button is one more stop for Tab.
        Loader {
            objectName: "dependencyActions"
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.iconSizes.small + Kirigami.Units.largeSpacing
            active: row.uses !== null
            visible: active

            sourceComponent: DependencyActions {
                owner: row
            }
        }

        DependencyEvidence {
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.iconSizes.small + Kirigami.Units.largeSpacing
            visible: row.evidence.length > 0
            evidence: row.evidence
            answer: row.evidence_text

            onCancelled: row.evidenceCancelled()
        }
    }

    onClicked: row.openToggled()
    // Enter on a button inside the row arrives here too.
    Keys.onReturnPressed: event => {
        event.accepted = row.activeFocus;

        if (event.accepted)
            row.openToggled();
    }
    Keys.onEnterPressed: event => {
        event.accepted = row.activeFocus;

        if (event.accepted)
            row.openToggled();
    }
    Keys.onLeftPressed: event => row.setOpen(false, event)
    Keys.onRightPressed: event => row.setOpen(true, event)
}
