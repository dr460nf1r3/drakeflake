pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../caches"

ColumnLayout {
    id: result

    required property var app
    // The last guided update changed flake.lock, and its system was not applied.
    property bool waiting: false
    readonly property var inputsModel: result.app.inputsModel
    readonly property var preview: result.inputsModel.preview
    readonly property bool failed: !!result.preview && result.preview.error.length > 0
    readonly property bool ready: !!result.preview && !result.failed
    readonly property var moved: result.ready ? result.preview.moved : []
    readonly property var changes: result.ready && result.preview.changes ? result.preview.changes : []
    readonly property var built: result.ready ? result.preview.built : []
    readonly property bool nothingToBuild: result.ready && result.preview.fetched === 0 && result.built.length === 0 && result.preview.generated === 0
    readonly property bool nothing: result.nothingToBuild && result.moved.length === 0

    spacing: Kirigami.Units.smallSpacing

    LoadingMessage {
        objectName: "previewLoading"
        Layout.fillWidth: true
        Layout.margins: Kirigami.Units.gridUnit * 2
        visible: result.inputsModel.previewing
        text: qsTr("Evaluating your system with the newest inputs…")
        explanation: qsTr("This takes about as long as the start of a rebuild. Your flake is not changed.")
    }

    Kirigami.PlaceholderMessage {
        objectName: "previewMissing"
        Layout.fillWidth: true
        Layout.margins: Kirigami.Units.gridUnit * 2
        visible: !result.preview && !result.inputsModel.previewing
        icon.name: "document-preview"
        text: qsTr("No preview of this target yet")

        helpfulAction: Kirigami.Action {
            text: qsTr("Preview")
            icon.name: "document-preview"
            enabled: result.app.systemModel.target_ready

            onTriggered: result.inputsModel.preview_update()
        }
    }

    Kirigami.InlineMessage {
        objectName: "previewError"
        Layout.fillWidth: true
        visible: result.failed
        type: Kirigami.MessageType.Error
        text: result.failed ? Helpers.richText(result.preview.error) : ""

        actions: [
            Kirigami.Action {
                objectName: "previewAgain"
                text: qsTr("Try Again")
                icon.name: "view-refresh"

                onTriggered: result.inputsModel.preview_update()
            },
            Kirigami.Action {
                objectName: "previewAssistant"
                visible: result.failed && result.preview.config_fails
                text: qsTr("Upgrade Assistant")
                icon.name: "arrow-up-double"
                tooltip: qsTr("Find the options you have to change first")

                onTriggered: result.app.showSection("upgrade")
            }
        ]
    }

    Controls.Label {
        objectName: "previewSummary"
        Layout.fillWidth: true
        visible: result.ready
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        text: {
            if (!result.ready)
                return "";

            if (result.nothing && result.waiting)
                return qsTr("The inputs are up to date and the new system is already built. Update and Build compares it again, so that you can apply it.");

            if (result.nothing)
                return qsTr("Everything is up to date. A rebuild has nothing to download or build.");

            if (result.nothingToBuild)
                return qsTr("The inputs have updates, but a rebuild has nothing to download or build.");

            const parts = [];

            if (result.preview.fetched === 1)
                parts.push(qsTr("Downloads %1 (%2 unpacked) in 1 store path.").arg(result.preview.download).arg(result.preview.unpacked));
            else if (result.preview.fetched > 1)
                parts.push(qsTr("Downloads %1 (%2 unpacked) in %3 store paths.").arg(result.preview.download).arg(result.preview.unpacked).arg(Helpers.count(result.preview.fetched)));

            parts.push(qsTr("Packages to build here: %1. Configuration files to generate: %2.").arg(Helpers.count(result.built.length)).arg(Helpers.count(result.preview.generated)));

            return parts.join(" ");
        }
    }

    SectionHeading {
        visible: result.ready && !result.nothing
        text: qsTr("Inputs")
    }

    Controls.Label {
        objectName: "previewNoInputs"
        Layout.fillWidth: true
        visible: result.ready && !result.nothing && result.moved.length === 0
        wrapMode: Text.Wrap
        text: qsTr("No input has an update. This is what your next rebuild does.")
    }

    Repeater {
        model: result.moved

        delegate: ChangeRow {
            required property var modelData

            objectName: "movedRow"
            name: modelData.input
            from: Helpers.shortRev(modelData.from)
            to: Helpers.shortRev(modelData.to)
        }
    }

    SectionHeading {
        visible: result.changes.length > 0
        text: qsTr("Other Versions (%1)").arg(result.changes.length)
    }

    Repeater {
        model: result.changes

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
        visible: result.ready && !result.nothing && result.preview.changes === null
        wrapMode: Text.Wrap
        opacity: 0.75
        text: qsTr("The versions are only compared for the system this machine runs.")
    }

    SectionHeading {
        visible: result.built.length > 0
        text: qsTr("Built on This Machine (%1)").arg(result.built.length)
    }

    Controls.Label {
        objectName: "previewBuilt"
        Layout.fillWidth: true
        visible: result.built.length > 0
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        text: result.built.map(build => build.seconds === null ? build.name : qsTr("%1 (the last build took %2)").arg(build.name).arg(Helpers.duration(build.seconds))).join("\n")
        font.family: Kirigami.Theme.fixedWidthFont.family
    }

    WhoHasIt {
        Layout.fillWidth: true
        visible: result.built.length > 0 && result.app.systemModel.capabilities.whole_system
        app: result.app
    }
}
