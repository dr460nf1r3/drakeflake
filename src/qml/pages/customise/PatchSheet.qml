pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

// Shows a patch before it is used.
Kirigami.Dialog {
    id: sheet

    required property var customise
    property string themeName: ""
    property bool downloaded: false
    readonly property var patch: sheet.customise.patch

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
