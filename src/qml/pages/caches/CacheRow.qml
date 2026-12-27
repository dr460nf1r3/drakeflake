pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../optiondetails"

Controls.Control {
    id: row

    required property var modelData
    required property string host
    // The host is this machine, so both columns should hold the same caches.
    required property bool isHere
    property bool canAdd: false
    readonly property var test: row.modelData.test

    signal testRequested
    signal keyRequested
    signal placeRequested(string file, int line)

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
            spacing: Kirigami.Units.smallSpacing

            Controls.Label {
                Layout.fillWidth: true
                textFormat: Text.PlainText
                wrapMode: Text.WrapAnywhere
                text: row.modelData.address
                font.bold: true
            }

            Flow {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                Tag {
                    objectName: "cacheOfHost"
                    visible: row.modelData.host
                    text: qsTr("set for %1").arg(row.host)
                    tone: "info"
                }

                Tag {
                    objectName: "cacheHere"
                    visible: row.modelData.here
                    text: qsTr("Nix on this machine")
                    tone: "positive"
                }
            }

            Controls.Label {
                objectName: "cacheKeyMissing"
                Layout.fillWidth: true
                visible: text.length > 0
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                color: Kirigami.Theme.neutralTextColor
                text: {
                    if (row.modelData.host_lacks_key)
                        return qsTr("%1 has no key with the name of this cache. Without its key Nix ignores what the cache offers.").arg(row.host);

                    return row.modelData.here_lacks_key ? qsTr("Nix on this machine has no key with the name of this cache. Without its key Nix ignores what the cache offers.") : "";
                }
            }

            Controls.Label {
                objectName: "cacheDifference"
                Layout.fillWidth: true
                visible: text.length > 0
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                text: {
                    if (!row.isHere || row.modelData.host === row.modelData.here)
                        return "";

                    return row.modelData.host ? qsTr("Not in use yet. Apply the configuration first.") : qsTr("Your configuration does not set it. It comes from another file, such as the nix.conf of your user.");
                }
            }

            LocationList {
                visible: row.modelData.places.length > 0
                locations: row.modelData.places

                onOpened: (file, line) => row.placeRequested(file, line)
            }

            Controls.Label {
                objectName: "cacheTest"
                Layout.fillWidth: true
                visible: !!row.test && !row.test.running
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                color: row.test && row.test.error.length > 0 ? Kirigami.Theme.negativeTextColor : Kirigami.Theme.positiveTextColor
                text: {
                    if (!row.test || row.test.running)
                        return "";

                    if (row.test.error.length > 0)
                        return row.test.error;

                    const time = qsTr("Answers in %1 ms.").arg(Math.round(row.test.seconds * 1000));
                    const store = qsTr("Store: %1.").arg(row.test.store_dir);
                    const priority = row.test.priority === null ? qsTr("It names no priority.") : qsTr("Priority: %1.").arg(row.test.priority);
                    return [time, store, priority].join(" ");
                }
            }
        }

        Controls.BusyIndicator {
            Layout.preferredWidth: Kirigami.Units.iconSizes.small
            Layout.preferredHeight: Kirigami.Units.iconSizes.small
            visible: row.modelData.testable && running
            running: row.test?.running === true
        }

        LabelButton {
            objectName: "addCacheKey"
            visible: row.modelData.host_lacks_key
            enabled: row.canAdd
            text: qsTr("Add Key…")
            icon.name: "list-add"

            onClicked: row.keyRequested()
        }

        LabelButton {
            objectName: "testCache"
            visible: row.modelData.testable
            enabled: row.test?.running !== true
            text: qsTr("Check Cache")
            icon.name: "network-connect"

            onClicked: row.testRequested()
        }
    }
}
