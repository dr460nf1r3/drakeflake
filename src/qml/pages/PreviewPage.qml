pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/helpers.js" as Helpers
import "changes/modes.js" as Modes

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property bool isPreview: true
    property var preview: ({
            files: [],
            error: ""
        })
    readonly property var can: page.app.systemModel.capabilities
    readonly property var modes: Modes.offered(page.can)
    property string mode: page.modes[0].value
    readonly property var chosen: page.modes.find(offered => offered.value === page.mode) ?? page.modes[0]
    readonly property bool canAsk: page.can.review.includes(page.chosen.value)
    readonly property var tourAnchors: ({
            file: files,
            apply: applyAction
        })

    function start(): void {
        const mode = page.chosen.value;

        if (page.canAsk && askFirst.checked) {
            page.app.reviewApply(mode);
            return;
        }

        if (mode === "save")
            page.app.pageStack.removePage(page);

        page.app.startApply(mode);
    }

    function refresh(): void {
        page.preview = page.app.changeModel.preview_files();
    }

    title: page.app.changeModel.count > 0 ? qsTr("Review and Apply") : qsTr("Preview")
    padding: Kirigami.Units.largeSpacing

    actions: [
        // Deaf to the second half of a double click on the button that opened the page.
        Kirigami.Action {
            id: applyAction

            objectName: "previewApply"
            text: page.chosen.button
            icon.name: page.chosen.icon
            displayHint: Kirigami.DisplayHint.KeepVisible
            enabled: Helpers.canApply(page.app)
            tooltip: page.chosen.hint

            onTriggered: if (!opening.running)
                page.start()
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

        GridLayout {
            Layout.fillWidth: true
            columns: 2
            columnSpacing: Kirigami.Units.largeSpacing
            rowSpacing: Kirigami.Units.smallSpacing

            FieldLabel {
                centered: true
                text: qsTr("Apply:")
            }

            FilterPicker {
                objectName: "applyMode"
                Layout.minimumWidth: Kirigami.Units.gridUnit * 14
                enabled: page.modes.length > 1
                options: page.modes
                currentValue: page.chosen.value
                purpose: qsTr("How to apply")

                onPicked: value => page.mode = value
            }

            Item {
            }

            Controls.Label {
                objectName: "modeHint"
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                opacity: 0.75
                text: page.chosen.hint
            }

            Item {
                visible: askFirst.visible
            }

            CheckBox {
                id: askFirst

                objectName: "askFirst"
                Layout.fillWidth: true
                visible: page.canAsk
                checked: true
                text: qsTr("Ask again after the build, before it is activated")
            }

            Item {
                visible: commitNote.visible
            }

            Controls.Label {
                id: commitNote

                Layout.fillWidth: true
                visible: page.app.settingsModel?.auto_commit === true
                wrapMode: Text.Wrap
                opacity: 0.75
                text: qsTr("The flake is committed afterwards, in a new git repository if it has none.")
            }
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
