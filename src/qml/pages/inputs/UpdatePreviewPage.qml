pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

Kirigami.ScrollablePage {
    id: page

    required property var app
    required property bool busy
    readonly property var inputsModel: page.app.inputsModel
    readonly property var preview: page.inputsModel.preview
    readonly property bool failed: !!page.preview && page.preview.error.length > 0
    readonly property bool ready: !!page.preview && !page.failed
    readonly property var moved: page.ready ? page.preview.moved : []
    readonly property var changes: page.ready && page.preview.changes ? page.preview.changes : []
    readonly property var built: page.ready ? page.preview.built : []
    readonly property bool nothing: page.ready && page.preview.fetched === 0 && page.built.length === 0 && page.preview.generated === 0

    signal updateRequested

    title: qsTr("Update Preview")

    actions: [
        Kirigami.Action {
            objectName: "previewUpdate"
            text: qsTr("Update All")
            icon.name: "system-upgrade"
            visible: page.moved.length > 0
            enabled: !page.busy
            tooltip: qsTr("Update every input to its newest revision (nix flake update)")

            onTriggered: page.updateRequested()
        },
        Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: page.app.pageStack.removePage(page)
        }
    ]

    ColumnLayout {
        spacing: Kirigami.Units.smallSpacing

        LoadingMessage {
            objectName: "previewLoading"
            Layout.fillWidth: true
            Layout.margins: Kirigami.Units.gridUnit * 2
            visible: page.inputsModel.previewing
            text: qsTr("Evaluating your system with the newest inputs…")
            explanation: qsTr("This takes about as long as the start of a rebuild. Your flake is not changed.")
        }

        Kirigami.InlineMessage {
            objectName: "previewError"
            Layout.fillWidth: true
            visible: page.failed
            type: Kirigami.MessageType.Error
            text: page.failed ? Helpers.richText(page.preview.error) : ""

            actions: [
                Kirigami.Action {
                    objectName: "previewAssistant"
                    text: qsTr("Upgrade Assistant")
                    icon.name: "arrow-up-double"
                    tooltip: qsTr("Find the options you have to change first")

                    onTriggered: page.app.showSection("upgrade")
                }
            ]
        }

        Controls.Label {
            objectName: "previewSummary"
            Layout.fillWidth: true
            visible: page.ready
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: {
                if (!page.ready)
                    return "";

                if (page.nothing)
                    return qsTr("Everything is up to date. A rebuild has nothing to download or build.");

                const parts = [];

                if (page.preview.fetched > 0)
                    parts.push(qsTr("Downloads %1 (%2 unpacked) in %3 store paths.").arg(page.preview.download).arg(page.preview.unpacked).arg(Helpers.count(page.preview.fetched)));

                parts.push(qsTr("Packages to build here: %1. Configuration files to generate: %2.").arg(Helpers.count(page.built.length)).arg(Helpers.count(page.preview.generated)));

                return parts.join(" ");
            }
        }

        SectionHeading {
            visible: page.ready && !page.nothing
            text: qsTr("Inputs")
        }

        Controls.Label {
            objectName: "previewNoInputs"
            Layout.fillWidth: true
            visible: page.ready && !page.nothing && page.moved.length === 0
            wrapMode: Text.Wrap
            text: qsTr("No input has an update. This is what your next rebuild does.")
        }

        Repeater {
            model: page.moved

            delegate: ChangeRow {
                required property var modelData

                objectName: "movedRow"
                name: modelData.input
                from: Helpers.shortRev(modelData.from)
                to: Helpers.shortRev(modelData.to)
            }
        }

        SectionHeading {
            visible: page.changes.length > 0
            text: qsTr("Other Versions (%1)").arg(page.changes.length)
        }

        Repeater {
            model: page.changes

            delegate: ChangeRow {
                required property var modelData

                objectName: "changeRow"
                name: modelData.name
                from: modelData.old.join(", ")
                to: modelData.new.join(", ")
                built: modelData.built
            }
        }

        Controls.Label {
            objectName: "previewOtherHost"
            Layout.fillWidth: true
            Layout.topMargin: Kirigami.Units.largeSpacing
            visible: page.ready && !page.nothing && page.preview.changes === null
            wrapMode: Text.Wrap
            opacity: 0.75
            text: qsTr("The versions are only compared for the system this machine runs.")
        }

        SectionHeading {
            visible: page.built.length > 0
            text: qsTr("Built on This Machine (%1)").arg(page.built.length)
        }

        Controls.Label {
            objectName: "previewBuilt"
            Layout.fillWidth: true
            visible: page.built.length > 0
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: page.built.join("\n")
            font.family: Kirigami.Theme.fixedWidthFont.family
        }
    }
}
