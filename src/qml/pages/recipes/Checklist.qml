pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "words.js" as Words

// What the user does by hand. The app runs none of the commands.
ColumnLayout {
    id: list

    required property var steps

    signal ticked(string id)

    spacing: Kirigami.Units.smallSpacing

    Clipboard {
        id: clipboard
    }

    Repeater {
        // The count, so that a tick does not make all rows again and take the focus.
        model: list.steps.length

        delegate: ColumnLayout {
            id: row

            required property int index
            readonly property var step: list.steps[row.index] ?? {
                id: "",
                text: "",
                command: "",
                line: "",
                must: false,
                ticked: false
            }

            objectName: "step_" + row.step.id
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            RowLayout {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                CheckBox {
                    objectName: "stepTick"
                    Layout.alignment: Qt.AlignTop
                    Accessible.name: stepText.text
                    checked: row.step.ticked

                    onToggled: list.ticked(row.step.id)
                }

                Controls.Label {
                    id: stepText

                    objectName: "stepText"
                    Layout.fillWidth: true
                    wrapMode: Text.Wrap
                    textFormat: Text.PlainText
                    text: Words.translate(row.step.text)
                }
            }

            Controls.Label {
                objectName: "stepMust"
                Layout.fillWidth: true
                visible: row.step.must && !row.step.ticked
                wrapMode: Text.Wrap
                font: Kirigami.Theme.smallFont
                color: Kirigami.Theme.neutralTextColor
                text: qsTr("Tick this to be able to stage the recipe.")
            }

            Copied {
                objectName: "stepCommand"
                language: "Bash"
                text: row.step.command
            }

            Copied {
                objectName: "stepLine"
                language: "Nix"
                text: row.step.line
            }
        }
    }

    component Copied: RowLayout {
        id: copied

        required property string language
        required property string text

        Layout.fillWidth: true
        visible: copied.text.length > 0
        spacing: Kirigami.Units.smallSpacing

        CodeBlock {
            Layout.fillWidth: true
            language: copied.language
            text: copied.text
        }

        LabelButton {
            objectName: "stepCopy"
            text: qsTr("Copy")
            icon.name: "edit-copy"

            onClicked: clipboard.copyText(copied.text)
        }
    }
}
