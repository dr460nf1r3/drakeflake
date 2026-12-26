pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "words.js" as Words

// One question with its answers. An answer that does not work here is left out, and the reason is below.
ColumnLayout {
    id: item

    required property var question
    property string home: ""
    readonly property bool isSwitch: item.question.kind === "switch"
    readonly property var open: item.question.choices.filter(choice => choice.missing === null)
    readonly property var reasons: item.question.choices.filter(choice => choice.missing !== null).map(choice => {
        const reason = Words.reason(choice.missing);
        return item.isSwitch ? reason : Words.choice(item.question, choice, item.home) + ": " + reason;
    })

    signal answered(string value)

    objectName: "question_" + item.question.id
    spacing: Kirigami.Units.smallSpacing

    Controls.Switch {
        objectName: "answerSwitch"
        Layout.fillWidth: true
        visible: item.isSwitch
        enabled: item.open.length > 1
        text: Words.translate(item.question.text)
        checked: item.question.answer === "yes"

        onToggled: item.answered(checked ? "yes" : "no")
    }

    Controls.Label {
        Layout.fillWidth: true
        visible: !item.isSwitch
        wrapMode: Text.Wrap
        textFormat: Text.PlainText
        text: Words.translate(item.question.text)
    }

    FilterPicker {
        objectName: "answerPicker"
        Layout.fillWidth: true
        Layout.maximumWidth: Kirigami.Units.gridUnit * 24
        visible: !item.isSwitch
        purpose: Words.translate(item.question.text)
        currentValue: item.question.answer
        options: item.open.map(choice => ({
                    value: choice.value,
                    label: Words.choice(item.question, choice, item.home),
                    hint: Words.translate(choice.hint)
                }))

        onPicked: value => item.answered(value)
    }

    Controls.Label {
        objectName: "questionHelp"
        Layout.fillWidth: true
        visible: text.length > 0
        wrapMode: Text.Wrap
        textFormat: Text.PlainText
        font: Kirigami.Theme.smallFont
        opacity: 0.75
        text: Words.translate(item.question.help)
    }

    Controls.Label {
        objectName: "questionDetected"
        Layout.fillWidth: true
        visible: item.question.detected
        wrapMode: Text.Wrap
        font: Kirigami.Theme.smallFont
        opacity: 0.75
        text: qsTr("Suggested for this computer.")
    }

    Controls.Label {
        objectName: "questionReasons"
        Layout.fillWidth: true
        visible: item.reasons.length > 0
        wrapMode: Text.Wrap
        textFormat: Text.PlainText
        font: Kirigami.Theme.smallFont
        color: Kirigami.Theme.neutralTextColor
        text: item.reasons.join("\n")
    }
}
