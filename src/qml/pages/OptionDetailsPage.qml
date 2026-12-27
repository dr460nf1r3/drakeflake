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
    readonly property string checkStatus: page.stagedState === "set" ? page.setting.check : ""
    readonly property var draft: page.app.drafts.of(page.optionName, page.specialisation)
    readonly property var shown: page.draft ?? page.app.drafts.saved(page.optionName, page.specialisation, page.info, page.info.valueInput ?? "")
    readonly property string editText: page.shown.text
    readonly property bool dirty: page.draft !== null
    property string stageError: ""
    readonly property string inputMode: page.shown.mode
    readonly property string priority: page.shown.priority
    readonly property string scopeHost: page.shown.host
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
        return page.changes.priority_choices(page.info.type, page.editText, page.inputMode, page.specialisation);
    }
    readonly property var start: page.app.drafts.start(page.optionName, page.specialisation, page.info, page.info.valueInput ?? "", page.priority)
    readonly property string shownPriority: page.priority.length > 0 ? page.priority : page.priorityInfo.implicit
    readonly property string templateHint: page.options.entry_parent(page.optionName).length > 0 ? qsTr("Each named entry has its own value for this option. Edit Entries… sets it for one of them.") : qsTr("Each named entry has its own value for this option, so it cannot be set here.")
    readonly property bool hostScopeAllowed: page.known && page.changes.host_scope_allowed(page.optionName)
    readonly property var hostInfo: {
        void page.app.optionModel.revision;

        return page.app.optionModel.details("networking.hostName");
    }
    readonly property var tourAnchors: ({
            value: currentValue,
            edit: editor,
            stage: changeActions.stageButton
        })
    readonly property string currentHost: page.hostInfo.valueState === Kinds.valueReady && typeof page.hostInfo.valueInput === "string" ? page.hostInfo.valueInput : ""

    function show(name: string, specialisation: string): void {
        page.specialisation = specialisation;
        page.optionName = name;
        page.stageError = "";
    }

    function change(change: var): void {
        page.app.drafts.edit(page.shown, change);
    }

    function changeSettings(mode: string, priority: string): void {
        const change = priority === page.priority ? {} : page.app.drafts.prioritised(page.shown, page.info, page.info.valueInput ?? "", priority);

        page.change(Object.assign(change, {
            mode: mode
        }));
    }

    function revert(): void {
        page.app.drafts.drop(page.shown);
        page.stageError = "";
    }

    // Typed text moves along, except to a scope that has some of its own.
    function chooseScope(specialisation: string, host: string): void {
        if (page.dirty)
            page.app.drafts.move(page.draft, specialisation, host);

        page.specialisation = specialisation;

        if (page.scopeHost !== host)
            page.change({
                host: host
            });
    }

    function focusEditor(): void {
        editor.valueField.nextItemInFocusChain().forceActiveFocus(Qt.TabFocusReason);
    }

    function requestHost(): void {
        if (page.hostScopeAllowed && page.hostInfo.valueState === Kinds.valueUnknown)
            page.app.optionModel.request_value("networking.hostName");
    }

    function edit(text: string): void {
        page.change({
            text: text
        });
    }

    function stage(): void {
        page.stageError = page.app.drafts.stage(page.shown, page.info.type);
    }

    // Deferred: right after a name change, `info` still describes the previous option.
    function requestValueIfUnknown(): void {
        if (page.known && page.info.valueState === Kinds.valueUnknown)
            page.options.request_value(page.optionName);
    }

    title: page.known ? page.info.name : qsTr("Option")
    padding: Kirigami.Units.largeSpacing

    actions: [
        Kirigami.Action {
            text: qsTr("Copy Name")
            icon.name: "edit-copy"
            displayHint: Kirigami.DisplayHint.IconOnly
            tooltip: qsTr("Copy the option name")

            onTriggered: clipboard.copyText(page.optionName)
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
        Qt.callLater(page.requestHost);

        Qt.callLater(page.requestValueIfUnknown);
    }
    onShownChanged: page.stageError = ""
    Component.onCompleted: {
        Qt.callLater(page.requestHost);

        Qt.callLater(page.requestValueIfUnknown);
    }

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Clipboard {
            id: clipboard
        }

        Kirigami.PlaceholderMessage {
            Layout.fillWidth: true
            Layout.maximumWidth: Kirigami.Units.gridUnit * 40
            Layout.alignment: Qt.AlignHCenter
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
            owner: page
            options: page.options
            optionName: page.optionName
            info: page.info
            stagedState: page.stagedState
            stagedSettings: page.setting.settings
            specialisation: page.specialisation
        }

        CurrentValueSection {
            id: currentValue

            Layout.fillWidth: true
            visible: page.known
            app: page.app
            info: page.info

            onEvaluateRequested: page.options.request_value(page.optionName)
            onOpenLocation: (file, line) => page.app.optionModel.open_in_editor(file, line)
        }

        RowLayout {
            Layout.fillWidth: true
            Layout.preferredHeight: Math.ceil(Math.max(changeHeading.implicitHeight, notStaged.implicitHeight)) + Kirigami.Units.largeSpacing
            visible: page.known
            spacing: Kirigami.Units.largeSpacing

            SectionHeading {
                id: changeHeading

                Layout.fillWidth: false
                text: qsTr("Change")
            }

            // Next to the heading, so the buttons below stay where they are.
            Tag {
                id: notStaged

                objectName: "notStaged"
                Layout.topMargin: Kirigami.Units.largeSpacing
                visible: page.dirty
                text: qsTr("not staged")
            }
        }

        InlineMessage {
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
            validation: page.validation
            priority: page.priority
            priorityInfo: page.priorityInfo
            shownPriority: page.shownPriority
            start: page.start
            changes: page.changes
            specialisation: page.specialisation
            specialisationsAllowed: page.app.systemModel.capabilities.specialisations
            elsewhere: page.setting.elsewhere
            hostScopeAllowed: page.hostScopeAllowed
            scopeHost: page.scopeHost
            currentHost: page.currentHost
            hostState: page.hostInfo.valueState || ""

            onEdited: text => page.edit(text)
            onSettingsEdited: (mode, priority) => page.changeSettings(mode, priority)
            onScopePicked: (specialisation, host) => page.chooseScope(specialisation, host)
        }

        ChangeActions {
            id: changeActions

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
            onWriteRequested: OwnFiles.write(page.app, page.info, page.draft)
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
