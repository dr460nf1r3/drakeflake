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
    readonly property real hintIndent: item.isSwitch ? answerSwitch.leftPadding + answerSwitch.indicator.width + answerSwitch.spacing : 0
    readonly property bool isList: item.question.kind === "list"
    readonly property bool isTyped: item.isList || ["text", "number", "secret"].includes(item.question.kind)
    readonly property string answer: item.question.answer
    readonly property string problem: item.question.problem ?? ""
    readonly property var open: item.question.choices.filter(choice => choice.missing === null)
    readonly property var reasons: item.question.choices.filter(choice => choice.missing !== null).map(choice => {
        const reason = Words.reason(choice.missing);
        return item.isSwitch ? reason : Words.choice(item.question, choice, item.home) + ": " + reason;
    })

    signal answered(string value)

    // The model tidies an answer up, which must not happen to a text while it is typed.
    function fill(): void {
        for (const field of [line, lines]) {
            if (!field.activeFocus && field.text !== item.answer)
                field.text = item.answer;
        }
    }

    objectName: "question_" + item.question.id
    spacing: Kirigami.Units.smallSpacing

    onAnswerChanged: item.fill()
    Component.onCompleted: item.fill()

    Switch {
        id: answerSwitch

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

    Controls.TextField {
        id: line

        objectName: "answerField"
        Layout.fillWidth: true
        visible: item.isTyped && !item.isList
        placeholderText: item.question.example
        inputMethodHints: item.question.kind === "number" ? Qt.ImhDigitsOnly : Qt.ImhNoAutoUppercase | Qt.ImhNoPredictiveText
        Accessible.name: Words.translate(item.question.text)

        onTextEdited: item.answered(line.text)

        FieldMenu {
            target: line
        }
    }

    Controls.TextArea {
        id: lines

        objectName: "answerLines"
        Layout.fillWidth: true
        Layout.minimumHeight: Kirigami.Units.gridUnit * 4
        visible: item.isList
        textFormat: TextEdit.PlainText
        placeholderText: item.question.example
        Accessible.name: Words.translate(item.question.text)

        // The text also changes when an answer is filled in.
        onTextChanged: {
            if (item.isList && lines.activeFocus)
                item.answered(lines.text);
        }
    }

    FilterPicker {
        objectName: "answerPicker"
        Layout.fillWidth: true
        Layout.maximumWidth: Kirigami.Units.gridUnit * 24
        visible: !item.isSwitch && item.open.length > 0
        purpose: Words.translate(item.question.text)
        currentValue: item.question.answer
        displayText: item.isTyped ? qsTr("Suggestions") : currentLabel
        options: item.open.map(choice => ({
                    value: choice.value,
                    label: Words.choice(item.question, choice, item.home),
                    hint: Words.translate(choice.hint)
                }))

        onPicked: value => item.answered(value)
    }

    Controls.Label {
        objectName: "questionProblem"
        Layout.fillWidth: true
        visible: item.problem.length > 0
        wrapMode: Text.Wrap
        textFormat: Text.PlainText
        font: Kirigami.Theme.smallFont
        color: item.problem === "empty" ? Kirigami.Theme.neutralTextColor : Kirigami.Theme.negativeTextColor
        text: Words.problem(item.problem)
    }

    Controls.Label {
        objectName: "questionSecret"
        Layout.fillWidth: true
        visible: item.question.kind === "secret"
        wrapMode: Text.Wrap
        font: Kirigami.Theme.smallFont
        opacity: 0.75
        text: qsTr("Enter the path of a file that holds the secret, not the secret itself. The file must not be in your flake.")
    }

    Controls.Label {
        objectName: "questionHelp"
        Layout.fillWidth: true
        Layout.leftMargin: item.hintIndent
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
        Layout.leftMargin: item.hintIndent
        visible: item.question.detected
        wrapMode: Text.Wrap
        font: Kirigami.Theme.smallFont
        opacity: 0.75
        text: qsTr("Suggested for this computer.")
    }

    Controls.Label {
        objectName: "questionReasons"
        Layout.fillWidth: true
        Layout.leftMargin: item.hintIndent
        visible: item.reasons.length > 0
        wrapMode: Text.Wrap
        textFormat: Text.PlainText
        font: Kirigami.Theme.smallFont
        color: Kirigami.Theme.neutralTextColor
        text: item.reasons.join("\n")
    }
}
