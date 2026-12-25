pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../caches"

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var installed: page.app.installedModel
    readonly property var builds: page.installed.builds
    property string error: ""

    function showLog(path: string): void {
        page.error = page.installed.show_build_log(path);

        if (page.error.length === 0)
            page.app.showSection("log");
    }

    title: qsTr("Build Times")

    actions: [
        CachesAction {
            objectName: "buildTimesCaches"
            app: page.app
        },
        Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: page.app.pageStack.removePage(page)
        }
    ]

    Component.onCompleted: page.installed.load_builds()

    ListView {
        id: list

        objectName: "buildTimesList"
        model: page.builds ? page.builds.rows : []
        currentIndex: -1

        header: ColumnLayout {
            width: ListView.view ? ListView.view.width : 0
            spacing: 0

            // It gets its text after the list has its place, which then stays below it.
            onHeightChanged: list.positionViewAtBeginning()

            Controls.Label {
                objectName: "buildTimesSummary"
                Layout.fillWidth: true
                padding: Kirigami.Units.largeSpacing
                visible: list.count > 0
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                text: page.builds ? qsTr("This machine spent %1 on builds for the running system.").arg(Helpers.duration(page.builds.seconds)) : ""
                font.bold: true
            }

            Controls.Label {
                objectName: "buildTimesRest"
                Layout.fillWidth: true
                padding: Kirigami.Units.largeSpacing
                topPadding: 0
                visible: list.count > 0
                opacity: 0.75
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                text: {
                    if (!page.builds)
                        return "";

                    const parts = [];

                    if (page.builds.short === 1)
                        parts.push(qsTr("1 more build took less than 10 seconds, %1.").arg(Helpers.duration(page.builds.short_seconds)));
                    else if (page.builds.short > 1)
                        parts.push(qsTr("%1 more builds took less than 10 seconds each, %2 together.").arg(Helpers.count(page.builds.short)).arg(Helpers.duration(page.builds.short_seconds)));

                    if (page.builds.untimed === 1)
                        parts.push(qsTr("1 more build, such as a unit, has no recorded time."));
                    else if (page.builds.untimed > 1)
                        parts.push(qsTr("%1 more builds, such as units, have no recorded time.").arg(Helpers.count(page.builds.untimed)));

                    parts.push(qsTr("A build that failed or was stopped and ran again later counts from its first start."));

                    return parts.join(" ");
                }
            }

            WhoHasIt {
                Layout.fillWidth: true
                Layout.margins: Kirigami.Units.largeSpacing
                Layout.topMargin: 0
                visible: list.count > 0 && page.app.systemModel.capabilities.whole_system
                app: page.app
                paths: page.builds ? page.builds.rows.map(row => row.path) : []
            }

            Kirigami.InlineMessage {
                objectName: "buildTimesError"
                Layout.fillWidth: true
                Layout.margins: Kirigami.Units.smallSpacing
                visible: page.error.length > 0
                type: Kirigami.MessageType.Error
                text: Helpers.richText(page.error)
            }
        }
        delegate: BuildTimeRow {
            id: row

            busy: page.app.systemModel.running

            onOptionRequested: page.app.showOption(row.modelData.reason.option)
            onLogRequested: page.showLog(row.modelData.path)
        }

        LoadingMessage {
            objectName: "buildTimesPlaceholder"
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4
            visible: list.count === 0
            busy: page.builds === null
            icon.name: page.builds ? "run-build" : ""
            text: page.builds ? qsTr("Nothing had to be compiled") : qsTr("Reading the build logs…")
            explanation: page.builds ? qsTr("Every package of the running system came from a binary cache or was built in less than 10 seconds.") : ""
        }
    }
}
