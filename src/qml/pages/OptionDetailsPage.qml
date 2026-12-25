pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "optiondetails"
import "../main/helpers.js" as Helpers
import "../main/kinds.js" as Kinds
import "ownfiles/open.js" as OwnFiles

Kirigami.ScrollablePage {
    id: page

    required property var app
    property var options: page.app.optionModel
    readonly property var changes: page.app.changeModel
    readonly property bool isOptionDetails: true
    property string optionName: ""
    property string specialisation: ""
    readonly property var info: {
        void page.options.revision;
        void page.changes.revision;

        return page.options.details(page.optionName);
    }
    readonly property bool known: page.info.name !== undefined
    readonly property bool editable: page.known && !page.info.readOnly && !page.info.templated
    readonly property var setting: {
        void page.changes.revision;
        return page.changes.setting(page.optionName, page.specialisation);
    }
    readonly property string stagedState: page.setting.state
    readonly property bool stored: page.stagedState === "set" || page.stagedState === "managed"
    readonly property string savedInput: page.stored ? page.setting.input : page.info.valueInput ?? ""
    readonly property string checkStatus: page.stagedState === "set" ? page.setting.check : ""
    property string editText: ""
    property bool dirty: false
    property string stageError: ""
    property string inputMode: "typed"
    property string priority: ""
    property string scopeHost: ""
    readonly property bool expressionMode: page.inputMode === "expression"
    readonly property string validation: {
        if (!page.editable || !(page.dirty || page.editText.length > 0))
            return "";
        return page.changes.validate(page.info.type, page.editText, page.inputMode);
    }
    readonly property string writeRefusal: {
        void page.changes.revision;
        return page.changes.own_refusal({
            name: page.optionName,
            specialisation: page.specialisation
        });
    }
    readonly property var priorityInfo: {
        if (!page.known)
            return {
                choices: [],
                implicit: ""
            };
        return page.changes.priority_choices(page.info.type, page.editText, page.inputMode);
    }
    readonly property string shownPriority: page.priority.length > 0 ? page.priority : page.priorityInfo.implicit
    readonly property string templateHint: page.options.entry_parent(page.optionName).length > 0 ? qsTr("Each named entry has its own value for this option. Edit Entries… sets it for one of them.") : qsTr("Each named entry has its own value for this option, so it cannot be set here.")
    readonly property bool hostScopeAllowed: page.known && page.changes.host_scope_allowed(page.optionName)
    readonly property var hostInfo: {
        void page.app.optionModel.revision;

        return page.app.optionModel.details("networking.hostName");
    }
    readonly property string currentHost: page.hostInfo.valueState === Kinds.valueReady && typeof page.hostInfo.valueInput === "string" ? page.hostInfo.valueInput : ""

    function draftKey(): string {
        return Helpers.changeKey("option", page.optionName, page.specialisation);
    }

    function keepDraft(): void {
        page.dirty = true;
        page.stageError = "";
        page.app.storeDraft(page.draftKey(), {
            name: page.optionName,
            text: page.editText,
            mode: page.inputMode,
            priority: page.priority,
            host: page.scopeHost,
            specialisation: page.specialisation
        });
    }

    function show(name: string, specialisation: string): void {
        const same = name === page.optionName;
        page.specialisation = specialisation;
        page.optionName = name;
        if (same)
            page.openEditor();
    }

    function openEditor(): void {
        const draft = page.app.unstagedDrafts[page.draftKey()];

        if (!draft) {
            page.resetEditor();
            return;
        }

        page.editText = draft.text;
        page.inputMode = draft.mode;
        page.priority = draft.priority;
        page.scopeHost = draft.host;
        page.dirty = true;
        page.stageError = "";
    }

    function refreshEditor(): void {
        if (!page.dirty)
            page.openEditor();
    }

    function resetEditor(): void {
        page.editText = page.savedInput;
        const settings = page.setting.settings;
        page.inputMode = settings.mode || "typed";
        page.priority = settings.priority || "";
        page.scopeHost = settings.host || "";
        page.dirty = false;
        page.stageError = "";
    }

    function revert(): void {
        page.app.storeDraft(page.draftKey(), null);
        page.resetEditor();
    }

    function editSettings(mode: string, priority: string): void {
        page.inputMode = mode;
        page.priority = priority;
        page.keepDraft();
    }

    // Typed text moves along, except to a scope that has some of its own.
    function chooseScope(specialisation: string, host: string): void {
        if (specialisation !== page.specialisation) {
            const from = page.draftKey();
            page.specialisation = specialisation;

            if (!page.dirty || page.app.unstagedDrafts[page.draftKey()]) {
                page.openEditor();
            } else {
                page.app.storeDraft(from, null);
            }
        }

        if (page.dirty || page.scopeHost !== host) {
            page.scopeHost = host;
            page.keepDraft();
        }
    }

    function requestHost(): void {
        if (page.hostScopeAllowed && page.hostInfo.valueState === Kinds.valueUnknown)
            page.app.optionModel.request_value("networking.hostName");
    }

    function edit(text: string): void {
        page.editText = text;
        page.keepDraft();
    }

    function stage(): void {
        const settings = {
            mode: page.inputMode,
            priority: editor.priorityShown ? page.priority : "",
            host: page.scopeHost,
            specialisation: page.specialisation
        };
        page.stageError = page.changes.stage_setting(page.info.name, page.info.type, page.editText, settings);
        if (page.stageError === "") {
            page.dirty = false;
            page.app.storeDraft(page.draftKey(), null);
        }
    }

    // Deferred: right after a name change, `info` still describes the previous option.
    function requestValueIfUnknown(): void {
        if (page.known && page.info.valueState === Kinds.valueUnknown)
            page.options.request_value(page.optionName);
    }

    title: page.known ? page.info.name : qsTr("Option")

    actions: [
        Kirigami.Action {
            text: qsTr("Copy Name")
            icon.name: "edit-copy"
            displayHint: Kirigami.DisplayHint.IconOnly
            tooltip: qsTr("Copy the option name")

            onTriggered: header.copyName()
        },
        Kirigami.Action {
            text: qsTr("Refresh")
            icon.name: "view-refresh"
            displayHint: Kirigami.DisplayHint.IconOnly
            tooltip: qsTr("Evaluate the current value again")
            enabled: page.known && page.info.valueState !== Kinds.valueLoading

            onTriggered: page.options.request_value(page.optionName)
        },
        Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: page.app.pageStack.removePage(page)
        }
    ]

    onOptionNameChanged: {
        page.openEditor();
        Qt.callLater(page.requestHost);

        Qt.callLater(page.requestValueIfUnknown);
    }
    // `info` and `setting` follow the name one after the other, and equal inputs hide that from savedInput.
    onSettingChanged: page.refreshEditor()
    onSavedInputChanged: page.refreshEditor()

    // Imperative: a binding to savedInput would break or overwrite the typing on the first edit.
    Component.onCompleted: {
        page.openEditor();
        Qt.callLater(page.requestHost);

        Qt.callLater(page.requestValueIfUnknown);
    }

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Kirigami.PlaceholderMessage {
            Layout.fillWidth: true
            objectName: "optionMissing"
            visible: !page.known
            icon.name: "dialog-question"
            text: qsTr("Option not found")
            explanation: Helpers.richText(page.optionName)
        }

        OptionHeader {
            id: header

            Layout.fillWidth: true
            visible: page.known
            app: page.app
            options: page.options
            optionName: page.optionName
            info: page.info
            stagedState: page.stagedState
            stagedSettings: page.setting.settings
            specialisation: page.specialisation
        }

        CurrentValueSection {
            Layout.fillWidth: true
            visible: page.known
            app: page.app
            info: page.info

            onEvaluateRequested: page.options.request_value(page.optionName)
            onOpenLocation: (file, line) => page.app.optionModel.open_in_editor(file, line)
        }

        SectionHeading {
            visible: page.known
            text: qsTr("Change")
        }

        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.known && !page.editable
            type: Kirigami.MessageType.Information
            // Escaped: "<name>" would otherwise be read as a tag and vanish.
            text: Helpers.richText(page.info.templated ? page.templateHint : qsTr("This option is read-only and cannot be set."))
        }

        SettingEditor {
            id: editor

            Layout.fillWidth: true
            visible: page.editable
            optionName: page.optionName
            editable: page.editable
            info: page.info
            editText: page.editText
            inputMode: page.inputMode
            priority: page.priority
            priorityInfo: page.priorityInfo
            shownPriority: page.shownPriority
            changes: page.changes
            specialisation: page.specialisation
            specialisationsAllowed: page.app.systemModel.capabilities.specialisations
            elsewhere: page.setting.elsewhere
            hostScopeAllowed: page.hostScopeAllowed
            scopeHost: page.scopeHost
            currentHost: page.currentHost
            hostState: page.hostInfo.valueState || ""

            onEdited: text => page.edit(text)
            onSettingsEdited: (mode, priority) => page.editSettings(mode, priority)
            onScopePicked: (specialisation, host) => page.chooseScope(specialisation, host)
        }

        ChangeActions {
            Layout.fillWidth: true
            editable: page.editable
            expressionMode: page.expressionMode
            kind: page.info.kind || ""
            validation: page.validation
            stageError: page.stageError
            dirty: page.dirty
            stagedState: page.stagedState
            checkStatus: page.checkStatus
            checkMessage: page.setting.checkMessage
            movable: page.specialisation.length === 0
            writeRefusal: page.writeRefusal

            onStageRequested: page.stage()
            onRevertRequested: page.revert()
            onUnstageRequested: {
                page.changes.unstage(Helpers.changeKey("option", page.optionName, page.specialisation));
                page.revert();
            }
            onRemoveRequested: page.changes.stage_reset_in(page.optionName, page.specialisation)
            onMoveRequested: OwnFiles.move(page.app, page.optionName)
            onWriteRequested: OwnFiles.write(page.app, page.info, page.draftKey())
        }

        OwnFileActions {
            Layout.fillWidth: true
            details: page
        }

        SecretAction {
            app: page.app
            info: page.info
            // The path of a secret is staged for all hosts.
            editable: page.editable && page.specialisation.length === 0 && page.scopeHost.length === 0

            onStaged: page.revert()
        }

        ReferenceSection {
            Layout.fillWidth: true
            app: page.app
            info: page.known ? page.info : ({})
        }
    }
}
