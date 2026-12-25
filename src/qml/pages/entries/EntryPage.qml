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
import "open.js" as Entries

Kirigami.ScrollablePage {
    id: page

    required property var app
    required property var options
    required property string entry
    required property string parentName
    // Just named in the dialog.
    property bool fresh: false
    readonly property bool isEntryForm: true
    readonly property var changes: page.app.changeModel
    property string specialisation: ""
    // The hosts follow what is saved and typed until one is chosen here.
    property var pickedHost: null
    readonly property var saved: {
        void page.changes.revision;
        return page.changes.entry_options(page.entry, page.specialisation).map(name => ({
                    name: name,
                    host: page.changes.setting(name, page.specialisation).settings.host || ""
                }));
    }
    readonly property string scopeHost: {
        const typed = page.drafts.map(draft => draft.name);
        const untouched = page.saved.filter(option => !typed.includes(option.name));
        return page.pickedHost ?? Form.commonHost(page.drafts.concat(untouched).map(option => option.host));
    }
    readonly property bool mixedHosts: page.scopeHost === "*"
    readonly property bool hostScopeAllowed: page.changes.host_scope_allowed(page.entry)
    property string query: ""
    property bool showAll: false
    property bool touched: false
    property var fields: []
    property var problems: ({})
    readonly property var shown: Form.visibleFields(page.fields, page.query, page.showAll)
    readonly property int hiddenCount: page.fields.length - Form.visibleFields(page.fields, "", false).length
    readonly property var drafts: Form.draftsOf(page.app.unstagedDrafts, page.entry, page.specialisation)
    readonly property var evaluated: {
        void page.options.revision;
        return page.options.entries(page.parentName);
    }
    readonly property bool loading: page.evaluated.state === Kinds.valueLoading || page.evaluated.state === Kinds.valueUnknown
    readonly property bool evaluatedEntry: page.evaluated.rows.some(row => row.option === page.entry)
    readonly property bool exists: {
        void page.changes.revision;
        return page.evaluatedEntry || page.changes.entries(page.parentName).some(row => row.option === page.entry && (row.managed || row.staged));
    }
    readonly property var missing: {
        void page.changes.revision;
        return page.evaluatedEntry ? [] : Form.missing(page.fields, name => page.textOf(name).length > 0);
    }
    readonly property var hostInfo: {
        void page.app.optionModel.revision;
        return page.app.optionModel.details("networking.hostName");
    }

    function textOf(name: string): string {
        const draft = page.app.unstagedDrafts[Helpers.changeKey("option", name, page.specialisation)];
        return draft ? draft.text : Form.savedText(page.changes.setting(name, page.specialisation), page.options.details(name));
    }

    // Fields move only while nothing is typed, so none jumps away from the cursor.
    function arrange(): void {
        if (!page.touched)
            page.fields = page.options.entry_fields(page.entry, page.changes.entry_options(page.entry, page.specialisation));
    }

    function load(): void {
        if (page.evaluated.state === Kinds.valueUnknown)
            page.options.request_entries(page.parentName);
        else if (page.evaluated.state !== Kinds.valueLoading)
            page.arrange();
    }

    // Only the entry itself, set to nothing, has no details.
    function typeOf(name: string): string {
        return page.options.details(name).type ?? "submodule";
    }

    function edit(name: string, change: var): void {
        const setting = page.changes.setting(name, page.specialisation);
        const saved = {
            name: name,
            text: page.textOf(name),
            mode: setting.settings.mode || "typed",
            priority: setting.settings.priority || "",
            host: page.mixedHosts ? setting.settings.host || "" : page.scopeHost,
            specialisation: page.specialisation
        };
        const key = Helpers.changeKey("option", name, page.specialisation);

        page.problems = Object.assign({}, page.problems, {
            [name]: ""
        });
        page.app.storeDraft(key, Object.assign(saved, page.app.unstagedDrafts[key], change));
    }

    function drop(name: string): void {
        page.problems = Object.assign({}, page.problems, {
            [name]: ""
        });
        page.app.storeDraft(Helpers.changeKey("option", name, page.specialisation), null);
    }

    function presetFields(): void {
        if (!page.fresh)
            return;
        for (const field of page.fields)
            if (field.preset.length > 0 && !page.app.unstagedDrafts[Helpers.changeKey("option", field.name, page.specialisation)] && page.changes.setting(field.name, page.specialisation).state === "")
                page.edit(field.name, {
                    text: field.preset
                });
    }

    function chooseScope(specialisation: string, host: string): void {
        const stays = specialisation === page.specialisation;

        Form.moveDrafts(page.app, page.entry, page.specialisation, specialisation, host);
        page.specialisation = specialisation;
        page.pickedHost = stays || host.length > 0 ? host : null;

        // What is saved for other hosts has to be staged again to follow.
        if (stays)
            for (const option of page.saved)
                if (option.host !== host)
                    page.edit(option.name, {
                        host: host
                    });

        page.arrange();
    }

    // Every problem is found first, so either all fields are staged or none.
    function stage(): void {
        const problems = {};

        for (const draft of page.drafts) {
            const error = draft.mode === "expression" ? page.changes.validate_expression(draft.text) : page.changes.validate(page.typeOf(draft.name), draft.text);
            if (error.length > 0)
                problems[draft.name] = error;
        }

        page.problems = problems;
        if (Object.keys(problems).length > 0)
            return;

        if (page.drafts.length === 0)
            problems[page.entry] = page.changes.stage_entry(page.entry, page.mixedHosts ? "" : page.scopeHost, page.specialisation);

        for (const draft of page.drafts) {
            const type = page.typeOf(draft.name);

            // A single value of a specialisation always wins, so its priority is not offered.
            const chosen = draft.specialisation.length === 0 || page.changes.priority_choices(type, draft.text, draft.mode).choices.includes("merge");
            const error = page.changes.stage_setting(draft.name, type, draft.text, {
                mode: draft.mode,
                priority: chosen ? draft.priority : "",
                host: draft.host,
                specialisation: draft.specialisation
            });

            if (error.length > 0)
                problems[draft.name] = error;
            else
                page.app.storeDraft(Helpers.changeKey("option", draft.name, draft.specialisation), null);
        }

        page.problems = problems;
    }

    title: page.entry.slice(page.parentName.length + 1)

    actions: [
        Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: page.app.pageStack.removePage(page)
        }
    ]
    header: SearchHeader {
        clear: page.app.vibrancy

        DebouncedSearchField {
            objectName: "fieldSearch"
            Layout.fillWidth: true
            placeholderText: qsTr("Search all %1 options of %2").arg(page.fields.length).arg(page.title)

            onQueryCommitted: query => page.query = query
        }
    }
    footer: EntryActions {
        clear: page.app.vibrancy
        drafts: page.drafts.length
        canStage: page.drafts.length > 0 || !page.exists
        exists: page.exists
        missing: page.missing.map(field => field.path)
        problems: Object.keys(page.problems).filter(name => page.problems[name].length > 0).map(name => (name.slice(page.entry.length + 1) || name) + ": " + page.problems[name])

        onStageRequested: page.stage()
        onDiscardRequested: {
            for (const draft of page.drafts)
                page.drop(draft.name);
            page.pickedHost = null;
        }

        OwnEntryActions {
            id: own

            objectName: "ownActions"
            Layout.fillWidth: true
            app: page.app
            options: page.options
            entry: page.entry
            parentName: page.parentName
            fields: page.fields
            drafts: page.drafts
            locations: page.evaluated.rows.find(row => row.option === page.entry)?.locations ?? []

            onProblemsFound: problems => page.problems = problems
            onWritten: name => page.drop(name)
            onRemoved: page.app.pageStack.removePage(page)
        }
    }

    onEvaluatedChanged: Qt.callLater(page.load)
    Component.onCompleted: {
        page.arrange();
        page.presetFields();
        Qt.callLater(page.load);
        if (page.hostScopeAllowed && page.hostInfo.valueState === Kinds.valueUnknown)
            Qt.callLater(() => page.app.optionModel.request_value("networking.hostName"));
    }

    ListView {
        id: list

        objectName: "fieldList"
        model: page.shown
        currentIndex: -1
        spacing: Kirigami.Units.largeSpacing
        leftMargin: Kirigami.Units.largeSpacing
        rightMargin: Kirigami.Units.largeSpacing
        // Half-typed text sits in a draft, but the cursor would be lost with the delegate.
        cacheBuffer: Kirigami.Units.gridUnit * 60

        header: ColumnLayout {
            width: ListView.view.width - ListView.view.leftMargin - ListView.view.rightMargin
            spacing: Kirigami.Units.largeSpacing

            HostScopePicker {
                objectName: "entryScope"
                Layout.fillWidth: true
                visible: page.hostScopeAllowed
                changes: page.changes
                specialisation: page.specialisation
                specialisationsAllowed: page.app.systemModel.capabilities.specialisations
                elsewhere: []
                mixedHosts: page.mixedHosts
                scopeHost: page.mixedHosts ? "" : page.scopeHost
                currentHost: page.hostInfo.valueState === Kinds.valueReady && typeof page.hostInfo.valueInput === "string" ? page.hostInfo.valueInput : ""
                hostState: page.hostInfo.valueState || ""

                onPicked: (specialisation, host) => page.chooseScope(specialisation, host)
            }

            Controls.Label {
                Layout.fillWidth: true
                visible: page.loading
                opacity: 0.75
                wrapMode: Text.Wrap
                text: qsTr("Reading what your configuration sets…")
            }
        }
        delegate: EntryField {
            id: field

            app: page.app
            options: page.options
            width: ListView.view.width - ListView.view.leftMargin - ListView.view.rightMargin
            specialisation: page.specialisation
            evaluated: page.evaluatedEntry
            ownPlace: own.place?.fields[field.modelData.name] ?? null
            heading: {
                if (page.query.length > 0 || (field.index > 0 && page.shown[field.index - 1]?.group === field.modelData.group))
                    return "";
                switch (field.modelData.group) {
                case "required":
                    return qsTr("Needed");
                case "set":
                    return qsTr("Set");
                case "usual":
                    return qsTr("Often Used");
                default:
                    return qsTr("All Others");
                }
            }
            problem: page.problems[field.modelData.name] ?? ""

            onEdited: change => {
                page.touched = true;
                page.edit(field.modelData.name, change);
            }
            onRevertRequested: page.drop(field.modelData.name)
            onEntriesRequested: Entries.showEntries(page.app, page.options, field.modelData.name, page)
        }
        footer: Item {
            width: ListView.view.width - ListView.view.leftMargin - ListView.view.rightMargin
            height: more.visible ? more.implicitHeight + Kirigami.Units.gridUnit * 2 : 0

            LabelButton {
                id: more

                objectName: "showAllFields"
                anchors.centerIn: parent
                visible: page.query.length === 0 && !page.showAll && page.hiddenCount > 0
                text: qsTr("Show %1 More Options").arg(page.hiddenCount)
                icon.name: "arrow-down"

                onClicked: {
                    const place = list.contentY;
                    page.showAll = true;
                    list.forceLayout();
                    list.contentY = place;
                }
            }
        }

        Kirigami.PlaceholderMessage {
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4
            visible: list.count === 0
            text: page.query.length > 0 ? qsTr("No matching options") : qsTr("This entry has no options")
        }
    }
}
