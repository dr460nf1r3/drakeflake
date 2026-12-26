pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

// Shows a patch before it is used.
Kirigami.Dialog {
    id: sheet

    required property var customise
    property string themeName: ""
    property bool downloaded: false
    readonly property var patch: sheet.customise.patch
    readonly property var pull: sheet.patch?.pull ?? null

    function pullText(): string {
        const text = {
            merged: qsTr("Merged pull request %1 #%2: %3"),
            closed: qsTr("Closed pull request %1 #%2: %3")
        };

        return Helpers.fill(text[sheet.pull.state] ?? qsTr("Open pull request %1 #%2: %3"), sheet.pull.repo, sheet.pull.number, sheet.pull.title);
    }

    objectName: "patchSheet"
    title: sheet.patch?.name ?? ""
    preferredWidth: Kirigami.Units.gridUnit * 44
    padding: Kirigami.Units.largeSpacing
    standardButtons: Kirigami.Dialog.NoButton

    customFooterActions: [
        Kirigami.Action {
            text: qsTr("Use Patch")
            icon.name: "list-add"

            onTriggered: sheet.customise.take_patch()
        },
        Kirigami.Action {
            text: qsTr("Cancel")
            icon.name: "dialog-cancel"

            onTriggered: sheet.close()
        }
    ]

    onPatchChanged: {
        if (sheet.patch)
            sheet.open();
        else
            sheet.close();
    }
    onClosed: {
        if (sheet.patch)
            sheet.customise.drop_patch();
    }

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Kirigami.InlineMessage {
            objectName: "patchStranger"
            Layout.fillWidth: true
            visible: sheet.downloaded
            type: Kirigami.MessageType.Warning
            text: qsTr("This is code of a stranger. It is built and runs on this system. Read it first.")
        }

        Kirigami.InlineMessage {
            objectName: "patchForeign"
            Layout.fillWidth: true
            visible: sheet.pull?.foreign === true
            type: Kirigami.MessageType.Warning
            text: Helpers.richText(Helpers.fill(qsTr("The pull request belongs to %1, and nixpkgs builds the package from another repository."), sheet.pull?.repo ?? ""))
        }

        Controls.Label {
            objectName: "patchPull"
            Layout.fillWidth: true
            visible: sheet.pull !== null
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: sheet.pull ? sheet.pullText() : ""
        }

        CodeBlock {
            Layout.fillWidth: true
            Layout.preferredWidth: Kirigami.Units.gridUnit * 44
            language: "Diff"
            themeName: sheet.themeName
            // Colouring a large text blocks the window.
            highlightNix: text.length < 50000
            text: sheet.patch?.text ?? ""
        }
    }
}
