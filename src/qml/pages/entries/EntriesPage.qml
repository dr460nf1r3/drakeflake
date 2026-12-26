pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../../main/kinds.js" as Kinds
import "open.js" as Entries
import "own.js" as Own
import "rows.js" as Rows

Kirigami.ScrollablePage {
    id: page

    required property var app
    required property var options
    required property string parentName
    readonly property bool isEntries: true
    readonly property var changes: page.app.changeModel
    readonly property var evaluated: {
        void page.options.revision;
        return page.options.entries(page.parentName);
    }
    readonly property var rows: {
        void page.changes.revision;
        return Rows.merged(page.parentName, page.evaluated.rows, page.changes.entries(page.parentName), page.app.drafts.all);
    }
    property bool onlyOwn: true
    property string query: ""
    readonly property var shown: Rows.shown(page.rows, page.onlyOwn, page.query)
    readonly property int hiddenCount: page.rows.length - page.rows.filter(Rows.isOwn).length
    readonly property alias newEntryDialog: newEntry
    readonly property alias removeOwnDialog: removeOwn
    readonly property bool loading: page.evaluated.state === Kinds.valueLoading
    readonly property var ownFiles: page.app.ownFilesModel.view
    readonly property var places: page.ownFiles.entries[page.parentName] ?? ({})
    readonly property var ownRows: page.rows.map(row => ({
                entry: row.option,
                files: Own.localFiles(row.locations)
            })).filter(row => row.files.length > 0)
    // Looked at again after a write.
    readonly property string wanted: [page.ownFiles.outcome.state, ...page.ownRows.map(row => [row.entry, ...row.files].join("\n"))].join("\n")

    function look(): void {
        if (page.ownRows.length > 0)
            page.app.ownFilesModel.look_at_entries(page.parentName, page.ownRows);
    }

    function focusSearch(): void {
        search.forceActiveFocus();
    }

    function load(): void {
        if (page.evaluated.state === Kinds.valueUnknown)
            page.options.request_entries(page.parentName);
    }

    function edit(entry: string, isNew: bool): void {
        Entries.showEntry(page.app, page.options, entry, page.parentName, page, isNew);
    }

    function discard(entry: string): void {
        for (const draft of page.app.drafts.below(entry))
            page.app.drafts.drop(draft);
    }

    function remove(row: var): void {
        if (row.risk === "none")
            page.changes.remove_entry(row.option);
        else
            removeDialog.ask(row);
    }

    title: qsTr("Entries of %1").arg(page.parentName)

    actions: [
        Kirigami.Action {
            text: qsTr("Add Entry…")
            icon.name: "list-add"

            onTriggered: newEntry.show()
        },
        Kirigami.Action {
            text: qsTr("Refresh")
            icon.name: "view-refresh"
            displayHint: Kirigami.DisplayHint.IconOnly
            tooltip: qsTr("Read the entries again")
            enabled: !page.loading

            onTriggered: page.options.request_entries(page.parentName)
        },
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
            id: search

            objectName: "entriesSearch"
            Layout.fillWidth: true
            placeholderText: qsTr("Search entries")

            onQueryCommitted: query => page.query = query
        }

        FilterPicker {
            objectName: "entriesFilter"
            options: [
                {
                    value: true,
                    label: qsTr("Set in your configuration")
                },
                {
                    value: false,
                    label: qsTr("All entries"),
                    hint: qsTr("With those that NixOS modules add")
                }
            ]
            currentValue: page.onlyOwn
            purpose: qsTr("Show")

            onPicked: value => page.onlyOwn = value
        }

        Controls.Label {
            objectName: "entriesSummary"
            Layout.fillWidth: true
            opacity: 0.75
            font: Kirigami.Theme.smallFont
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: {
                if (page.loading)
                    return qsTr("Reading the entries of your configuration…");
                if (page.onlyOwn && page.hiddenCount > 0)
                    return page.hiddenCount === 1 ? qsTr("1 entry of a module is hidden.") : qsTr("%1 entries of modules are hidden.").arg(page.hiddenCount);
                return page.rows.length === 1 ? qsTr("1 entry") : qsTr("%1 entries").arg(page.rows.length);
            }
        }

        Kirigami.InlineMessage {
            objectName: "entriesError"
            Layout.fillWidth: true
            visible: page.evaluated.error.length > 0 && !page.loading
            type: Kirigami.MessageType.Warning
            text: Helpers.richText(qsTr("The entries of your configuration could not be read. You can still add one. %1").arg(page.evaluated.error))

            actions: [
                Kirigami.Action {
                    text: qsTr("Try Again")
                    icon.name: "view-refresh"

                    onTriggered: page.options.request_entries(page.parentName)
                }
            ]
        }
    }

    onEvaluatedChanged: Qt.callLater(page.load)
    onWantedChanged: Qt.callLater(page.look)
    Component.onCompleted: {
        Qt.callLater(page.load);
        Qt.callLater(page.look);
    }

    ListView {
        id: list

        objectName: "entriesList"
        model: page.shown
        currentIndex: -1

        delegate: EntryRow {
            id: entryRow

            width: ListView.view.width
            place: page.places[entryRow.modelData.option] ?? null

            onOpened: option => page.edit(option, false)
            onLocationOpened: (file, line) => page.options.open_in_editor(file, line)
            onRemoveRequested: row => page.remove(row)
            onOwnRemovalRequested: option => removeOwn.ask(option, entryRow.place)
            onRestoreRequested: option => page.changes.unstage_entry(option)
            onDiscardRequested: option => page.discard(option)
        }

        Keys.onReturnPressed: (list.currentItem as Controls.ItemDelegate)?.clicked()
        Keys.onEnterPressed: (list.currentItem as Controls.ItemDelegate)?.clicked()

        ClearSelection {
            view: list
        }

        LoadingMessage {
            anchors.centerIn: parent
            width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
            visible: list.count === 0
            busy: page.loading
            text: page.loading ? qsTr("Reading the entries…") : page.query.length > 0 ? qsTr("No matching entries") : qsTr("No entries yet")
            explanation: page.loading || page.query.length > 0 ? "" : qsTr("Each entry has a name and settings of its own.")

            helpfulAction: Kirigami.Action {
                enabled: !page.loading && page.query.length === 0
                text: qsTr("Add Entry…")
                icon.name: "list-add"

                onTriggered: newEntry.show()
            }
        }
    }

    NewEntryDialog {
        id: newEntry

        options: page.options
        parentName: page.parentName
        taken: page.rows.map(row => row.option)

        onNamed: entry => page.edit(entry, true)
    }

    RemoveOwnDialog {
        id: removeOwn

        app: page.app
        parentName: page.parentName
    }

    RemoveEntryDialog {
        id: removeDialog

        onConfirmed: entry => page.changes.remove_entry(entry)
    }
}
