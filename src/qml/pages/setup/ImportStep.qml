pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../../main/kinds.js" as Kinds

ColumnLayout {
    id: step

    required property var setupModel
    required property string host
    property bool wholeSystem: true
    required property bool targetReady
    required property string highlightTheme
    // A found import starts the load again, which leaves no target for a while.
    property string shownLine: ""
    // A new output folder keeps the target ready, and the setup model notifies when the target changes.
    readonly property string line: {
        void step.setupModel.import_status;
        return step.targetReady ? step.setupModel.import_line() : "";
    }

    spacing: Kirigami.Units.largeSpacing

    onLineChanged: {
        if (step.line.length > 0)
            step.shownLine = step.line;
    }

    Controls.Label {
        objectName: "importHint"
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        textFormat: Text.MarkdownText
        text: (step.wholeSystem ? qsTr("Add this import to the configuration of **%1**, for example in its `configuration.nix`. If it already has an `imports` list, add the path to it. Paths are relative to the file that contains the import. This is the path from the top folder of the flake:") : qsTr("Add this import to the home of **%1**, for example in its `home.nix`. If it already has an `imports` list, add the path to it. You can also add only the path to the `modules` list of `homeManagerConfiguration` in `flake.nix`. Paths are relative to the file that contains them. This is the path from the top folder of the flake:")).arg(Helpers.escapeMarkdown(step.host))
    }

    CodeBlock {
        objectName: "importLine"
        Layout.fillWidth: true
        themeName: step.highlightTheme
        text: step.shownLine
    }

    Controls.Label {
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        opacity: 0.75
        font: Kirigami.Theme.smallFont
        textFormat: Text.PlainText
        text: qsTr("Check Import writes the generated file if it does not exist yet, adds it to git (flakes only see tracked files) and evaluates your host to see whether it imports the file.")
    }

    RowLayout {
        spacing: Kirigami.Units.largeSpacing

        LabelButton {
            text: qsTr("Check Import")
            icon.name: "dialog-ok"
            highlighted: step.setupModel.import_status !== Kinds.importImported
            enabled: step.targetReady && step.setupModel.import_status !== Kinds.importChecking

            onClicked: step.setupModel.check_import()
        }

        Controls.BusyIndicator {
            visible: step.setupModel.import_status === Kinds.importChecking
            running: visible
            Layout.preferredHeight: Kirigami.Units.iconSizes.sizeForLabels
            Layout.preferredWidth: Kirigami.Units.iconSizes.sizeForLabels
        }

        Controls.Label {
            visible: step.setupModel.import_status === Kinds.importChecking
            textFormat: Text.PlainText
            text: qsTr("Evaluating %1…").arg(step.host)
        }
    }

    InlineMessage {
        objectName: "importedMessage"
        Layout.fillWidth: true
        visible: step.setupModel.import_status === Kinds.importImported
        type: Kirigami.MessageType.Positive
        text: Helpers.richText(qsTr("%1 imports the generated file. You are all set.").arg(step.host))
    }

    InlineMessage {
        Layout.fillWidth: true
        visible: step.setupModel.import_status === Kinds.importMissing
        type: Kirigami.MessageType.Warning
        text: Helpers.richText(qsTr("%1 does not import the generated file yet. Add the line above, save the file and check again.").arg(step.host))
    }

    InlineMessage {
        Layout.fillWidth: true
        visible: step.setupModel.import_status === Kinds.importFailed
        type: Kirigami.MessageType.Error
        text: Helpers.richText(qsTr("The check failed: %1").arg(step.setupModel.import_error))
    }
}
