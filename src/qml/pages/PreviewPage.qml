pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/helpers.js" as Helpers

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property bool isPreview: true
    property var preview: ({
            files: [],
            error: ""
        })
    property string pendingMode: ""
    readonly property var tourAnchors: ({
            file: files
        })

    function refresh(): void {
        page.preview = page.app.changeModel.preview_files();
    }

    title: qsTr("Preview")

    actions: [
        // Another text than the button that opened the page, and deaf to the second half of a double click on it.
        Kirigami.Action {
            objectName: "previewApply"
            text: qsTr("Save and Build")
            icon.name: "run-build"
            displayHint: Kirigami.DisplayHint.KeepVisible
            enabled: Helpers.canApply(page.app)
            visible: page.pendingMode !== ""
            tooltip: qsTr("Save the file and build the system, then ask before it is activated")

            onTriggered: if (!opening.running)
                page.app.reviewApply(page.pendingMode)
        },
        Kirigami.Action {
            text: qsTr("Copy")
            icon.name: "edit-copy"
            displayHint: Kirigami.DisplayHint.IconOnly
            tooltip: qsTr("Copy all files")

            onTriggered: clipboard.copyText(page.app.changeModel.preview())
        },
        Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: page.app.pageStack.removePage(page)
        }
    ]

    onPendingModeChanged: opening.restart()
    Component.onCompleted: {
        page.refresh();
        opening.restart();
    }

    Connections {

        // Deferred: never call back into a model from inside its own signal.
        function onChanged(): void {
            Qt.callLater(page.refresh);
        }

        target: page.app.changeModel
    }

    Timer {
        id: opening

        interval: Application.styleHints.mouseDoubleClickInterval
    }

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Clipboard {
            id: clipboard
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: page.pendingMode !== "" && page.preview.error.length === 0
            wrapMode: Text.Wrap
            text: qsTr("These files are written, and then the system is built. You are asked before it is activated.")
        }

        ErrorMessage {
            objectName: "previewError"
            Layout.fillWidth: true
            problems: page.preview.error.length > 0 ? page.preview.error.split("\n") : []
        }

        ColumnLayout {
            id: files

            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            Repeater {
                model: page.preview.files

                delegate: ColumnLayout {
                    id: file

                    required property var modelData

                    Layout.fillWidth: true
                    spacing: Kirigami.Units.smallSpacing

                    Controls.Label {
                        objectName: "previewFile"
                        Layout.fillWidth: true
                        textFormat: Text.PlainText
                        wrapMode: Text.WrapAnywhere
                        font.family: Kirigami.Theme.fixedWidthFont.family
                        font.bold: true
                        text: file.modelData.file
                    }

                    CodeBlock {
                        Layout.fillWidth: true
                        themeName: page.app.highlightTheme
                        text: file.modelData.text
                    }
                }
            }
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: page.preview.files.length > 0
            wrapMode: Text.Wrap
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            text: qsTr("The line drakeflake-state holds the settings for the app. It is shortened here.")
        }
    }
}
