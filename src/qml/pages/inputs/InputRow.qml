pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../../main/kinds.js" as Kinds

Controls.Control {
    id: row

    required property var modelData
    required property var app
    required property bool checking
    required property bool busy
    required property bool open
    readonly property var check: row.modelData.check || null
    readonly property string inputState: {
        if (row.modelData.follows)
            return Kinds.inputFollows;

        // A cancelled check says nothing about the input, so it shows like one never checked.
        if (!row.check || row.check.state === Kinds.inputCancelled)
            return row.checking ? Kinds.inputChecking : Kinds.inputUnknown;

        return row.check.state;
    }
    readonly property var nested: row.modelData.nested || []

    signal toggled
    signal updateRequested
    signal removeRequested

    padding: Kirigami.Units.largeSpacing

    background: Item {
        TapHandler {
            enabled: row.nested.length > 0

            onTapped: row.toggled()
        }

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
            spacing: Kirigami.Units.smallSpacing

            Flow {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                Controls.Label {
                    textFormat: Text.PlainText
                    text: row.modelData.name

                    font {
                        family: Kirigami.Theme.fixedWidthFont.family
                        bold: true
                    }
                }

                Tag {
                    visible: row.modelData.kind.length > 0 && !row.modelData.follows
                    text: row.modelData.kind
                }

                Tag {
                    visible: row.inputState === Kinds.inputAvailable
                    text: qsTr("update available")
                    tone: "warning"
                }

                Tag {
                    visible: row.inputState === Kinds.inputUpToDate
                    text: qsTr("up to date")
                    tone: "positive"
                }

                Tag {
                    visible: row.inputState === Kinds.inputFailed
                    text: qsTr("check failed")
                    tone: "negative"
                }

                Tag {
                    visible: row.modelData.pinned
                    text: qsTr("pinned")
                }
            }

            LinkLabel {
                Layout.fillWidth: true
                visible: !row.modelData.follows
                url: row.modelData.web_url || ""
                text: row.modelData.web_url ? Helpers.link(row.modelData.web_url, row.modelData.source) : Helpers.escapeHtml(row.modelData.source)
                font.family: Kirigami.Theme.fixedWidthFont.family

                onLinkActivated: link => row.app.openExternal(link)
            }

            Controls.Label {
                Layout.fillWidth: true
                visible: !!row.modelData.follows
                opacity: 0.75
                text: qsTr("Follows the input “%1”: it is locked with that input.").arg(row.modelData.follows || "")
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
            }

            LinkLabel {
                Layout.fillWidth: true
                visible: !!row.modelData.rev
                opacity: 0.75
                wrapMode: Text.Wrap
                url: row.modelData.commit_url || ""
                text: {
                    const rev = Helpers.shortRev(row.modelData.rev || "");
                    const linked = row.modelData.commit_url ? Helpers.link(row.modelData.commit_url, rev) : Helpers.escapeHtml(rev);
                    const date = Helpers.dateWithAge(row.modelData.last_modified);
                    return date.length > 0 ? qsTr("Locked at %1 · %2").arg(linked).arg(date) : qsTr("Locked at %1").arg(linked);
                }

                onLinkActivated: link => row.app.openExternal(link)
            }

            LinkLabel {
                objectName: "newestUpstream"
                Layout.fillWidth: true
                visible: row.inputState === Kinds.inputAvailable
                wrapMode: Text.Wrap
                color: Kirigami.Theme.neutralTextColor
                url: row.check ? row.check.compare_url || "" : ""
                text: {
                    const rev = Helpers.escapeHtml(Helpers.shortRev(row.check ? row.check.rev || "" : ""));
                    return url.length > 0 ? qsTr("Newest upstream: %1 · %2").arg(rev).arg(Helpers.link(url, qsTr("see all changes"))) : qsTr("Newest upstream: %1").arg(rev);
                }

                onLinkActivated: link => row.app.openExternal(link)
            }

            Controls.Label {
                Layout.fillWidth: true
                visible: row.inputState === Kinds.inputNotCheckable || row.inputState === Kinds.inputFailed
                opacity: row.inputState === Kinds.inputFailed ? 1 : 0.75
                color: row.inputState === Kinds.inputFailed ? Kirigami.Theme.negativeTextColor : Kirigami.Theme.textColor
                wrapMode: Text.Wrap
                textFormat: Text.PlainText
                text: {
                    if (!row.check)
                        return "";

                    return row.inputState === Kinds.inputFailed ? qsTr("Could not check: %1").arg(row.check.error || "") : qsTr("Not checked: %1").arg(row.check.reason || "");
                }
            }

            Kirigami.LinkButton {
                visible: row.nested.length > 0
                horizontalAlignment: Text.AlignLeft

                action: Kirigami.Action {
                    text: row.nested.length === 1 ? qsTr("1 input of its own") : qsTr("%1 inputs of its own").arg(row.nested.length)

                    onTriggered: row.toggled()
                }
            }

            Repeater {
                model: row.open ? row.nested : []

                delegate: NestedInput {
                    Layout.fillWidth: true
                    Layout.leftMargin: Kirigami.Units.gridUnit
                    parentName: row.modelData.name
                }
            }
        }

        Controls.BusyIndicator {
            id: checkingIndicator

            Layout.preferredWidth: Kirigami.Units.iconSizes.sizeForLabels
            Layout.preferredHeight: Kirigami.Units.iconSizes.sizeForLabels
            visible: row.inputState === Kinds.inputChecking
            running: checkingIndicator.visible
        }

        ColumnLayout {
            Layout.fillWidth: false
            Layout.alignment: Qt.AlignTop
            spacing: Kirigami.Units.smallSpacing

            LabelButton {
                objectName: "updateButton"
                Layout.fillWidth: true
                visible: !row.modelData.follows && !row.modelData.pinned
                text: qsTr("Update")
                icon.name: "system-upgrade"
                highlighted: row.inputState === Kinds.inputAvailable
                enabled: !row.busy

                onClicked: row.updateRequested()
            }

            LabelButton {
                objectName: "removeButton"
                Layout.fillWidth: true
                text: qsTr("Remove Input…")
                icon.name: "edit-delete"
                enabled: !row.busy

                onClicked: row.removeRequested()
            }
        }
    }
}
