pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../../main/kinds.js" as Kinds
import "../optiondetails"
import "form.js" as Form
import "own.js" as Own

ColumnLayout {
    id: field

    required property var app
    required property var options
    required property int index
    required property var modelData
    required property string specialisation
    // The entry is part of the evaluated configuration, so its options have values.
    required property bool evaluated
    required property string heading
    required property string problem
    // Where a file of the user sets the option.
    property var ownPlace: null
    property bool expanded: false
    readonly property var changes: field.app.changeModel
    readonly property string name: field.modelData.name
    readonly property string key: Helpers.changeKey("option", field.name, field.specialisation)
    readonly property var info: {
        void field.options.revision;
        return field.options.details(field.name);
    }
    readonly property var setting: {
        void field.changes.revision;
        return field.changes.setting(field.name, field.specialisation);
    }
    readonly property var draft: field.app.drafts.of(field.name, field.specialisation)
    readonly property var shown: field.draft ?? field.app.drafts.saved(field.name, field.specialisation, field.info, Form.unsetText(field.info))
    readonly property string text: field.shown.text
    readonly property string mode: field.shown.mode
    readonly property string priority: field.shown.priority
    readonly property var start: field.app.drafts.start(field.name, field.specialisation, field.info, Form.unsetText(field.info), field.priority)
    readonly property bool expression: field.mode === "expression"
    readonly property string validation: field.draft ? field.changes.validate(field.info.type, field.text, field.mode) : ""

    signal edited(var change)
    signal revertRequested
    signal entriesRequested

    // A value is evaluated only where one can differ from the default, or where the user asks.
    function evaluate(): void {
        if (field.evaluated && !field.modelData.entries && field.info.valueState === Kinds.valueUnknown && (field.expanded || field.modelData.group !== "other"))
            field.options.request_value(field.name);
    }

    spacing: Kirigami.Units.smallSpacing

    onInfoChanged: Qt.callLater(field.evaluate)
    onEvaluatedChanged: Qt.callLater(field.evaluate)
    onExpandedChanged: field.evaluate()
    Component.onCompleted: Qt.callLater(field.evaluate)

    SectionHeading {
        visible: field.heading.length > 0
        text: field.heading
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        NameLabel {
            Layout.fillWidth: true
            name: field.modelData.path
        }

        Tag {
            visible: (field.info.userFiles || []).length > 0
            Layout.maximumWidth: implicitWidth
            text: qsTr("set in your configuration")
            tone: "positive"
        }

        Tag {
            objectName: "fieldState"
            visible: field.draft !== null || field.setting.state.length > 0
            text: field.draft !== null ? qsTr("not staged") : field.setting.state === Kinds.stagedManaged ? qsTr("managed") : field.setting.state === Kinds.stagedReset ? qsTr("staged reset") : qsTr("staged")
            tone: field.draft !== null ? "neutral" : field.setting.state === Kinds.stagedManaged ? "positive" : "warning"
        }

        IconButton {
            visible: field.draft !== null
            text: qsTr("Revert")
            icon.name: "document-revert"

            onClicked: field.revertRequested()
        }

        IconButton {
            visible: field.draft === null && (field.setting.state === Kinds.stagedSet || field.setting.state === Kinds.stagedReset)
            text: qsTr("Unstage")
            icon.name: "edit-undo"

            onClicked: field.changes.unstage(field.key)
        }

        IconButton {
            visible: field.draft === null && field.setting.state === Kinds.stagedManaged
            text: qsTr("Remove from DrakeFlake File")
            icon.name: "edit-delete"

            onClicked: field.changes.stage_reset_in(field.name, field.specialisation)
        }

        IconButton {
            objectName: "expandField"
            text: field.expanded ? qsTr("Show Less") : qsTr("Show Description and Settings")
            icon.name: field.expanded ? "go-up" : "go-down"

            onClicked: field.expanded = !field.expanded
        }
    }

    Controls.Label {
        Layout.fillWidth: true
        visible: !field.expanded && text.length > 0
        textFormat: Text.PlainText
        text: field.modelData.summary
        opacity: 0.75
        wrapMode: Text.Wrap
        maximumLineCount: 2
        elide: Text.ElideRight
    }

    LabelButton {
        objectName: "nestedEntries"
        visible: field.modelData.entries
        text: qsTr("Edit Entries…")
        icon.name: "document-edit"

        onClicked: field.entriesRequested()
    }

    ValueEditor {
        objectName: "fieldEditor"
        Layout.fillWidth: true
        visible: !field.modelData.entries
        info: field.expression ? {
            kind: Kinds.editorRaw
        } : field.info
        text: field.text
        byWords: field.start.byWords

        onEdited: text => field.edited({
                text: text
            })
    }

    ItemsNote {
        Layout.fillWidth: true
        visible: !field.modelData.entries && field.info.kind === Kinds.editorList
        info: field.info
        start: field.start
        text: field.text
        typed: !field.expression
    }

    EntryHint {
        objectName: "ownField"
        text: field.ownPlace === null ? "" : Own.noteOf(field.ownPlace)
    }

    Controls.Label {
        visible: field.info.valueState === Kinds.valueLoading || field.info.valueState === Kinds.valueError
        font: Kirigami.Theme.smallFont
        opacity: 0.75
        text: field.info.valueState === Kinds.valueError ? qsTr("The current value could not be evaluated.") : qsTr("Evaluating the current value…")
    }

    SecretWarning {
        Layout.fillWidth: true
        file: field.info.secretFile ?? null
    }

    ErrorMessage {
        Layout.fillWidth: true
        problem: field.problem || (field.text.length > 0 ? field.validation : "")
    }

    CheckStatus {
        Layout.fillWidth: true
        visible: field.draft === null && field.setting.check.length > 0
        check: field.setting.check
        message: field.setting.checkMessage
    }

    Loader {
        Layout.fillWidth: true
        active: field.expanded
        visible: active

        sourceComponent: FieldDetails {
            app: field.app
            info: field.info
            changes: field.changes
            text: field.text
            mode: field.mode
            priority: field.priority
            specialisation: field.specialisation
            settable: !field.modelData.entries

            onEdited: change => field.edited(change)
            onPriorityPicked: priority => field.edited(field.app.drafts.prioritised(field.shown, field.info, Form.unsetText(field.info), priority))
        }
    }
}
