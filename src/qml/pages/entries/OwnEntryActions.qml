pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../ownfiles/open.js" as OwnFiles
import "own.js" as Own

ColumnLayout {
    id: own

    required property var app
    required property var options
    required property string entry
    required property string parentName
    required property var fields
    required property var drafts
    required property var locations
    property string picked: ""
    // By name, the drafts as they were when the review opened.
    property var sent: ({})
    readonly property var changes: own.app.changeModel
    readonly property var ownFiles: own.app.checkupModel.own_files
    readonly property string stage: own.ownFiles.outcome.state
    readonly property bool landed: OwnFiles.isWritten(own.stage)
    readonly property var files: Own.localFiles(own.locations)
    readonly property var place: own.ownFiles.entries[own.entry]?.[own.entry] ?? null
    readonly property var target: own.place?.files.find(file => file.path === own.picked) ?? own.place?.files[0] ?? null
    readonly property var typed: {
        void own.changes.revision;
        void own.options.revision;

        if (own.target === null)
            return [];
        return own.drafts.map(draft => ({
                    draft: draft,
                    refusal: Own.refusal(draft, own.changes.setting(draft.name, draft.specialisation), own.options.details(draft.name), own.place, own.target)
                }));
    }
    readonly property var writable: own.typed.filter(each => each.refusal.length === 0).map(each => each.draft)
    readonly property alias removeDialog: removal
    // Looked at again after a write.
    readonly property string wanted: [own.stage, own.fields.length, ...own.files].join("\n")

    signal problemsFound(var problems)
    signal written(string name)
    signal removed

    function look(): void {
        if (own.files.length === 0 || own.fields.length === 0)
            return;

        own.app.checkupModel.look_at_entries(own.entry, [
            {
                entry: own.entry,
                files: own.files,
                fields: own.fields.filter(field => !field.entries).map(field => ({
                            name: field.name,
                            type: own.options.details(field.name).type ?? ""
                        }))
            }
        ]);
    }

    function write(): void {
        const fields = own.writable.map(draft => ({
                    name: draft.name,
                    type: own.options.details(draft.name).type ?? "",
                    input: draft.text
                }));
        const problems = {};

        for (const field of fields) {
            const error = own.changes.validate(field.type, field.input);
            if (error.length > 0)
                problems[field.name] = error;
        }

        own.problemsFound(problems);

        if (Object.keys(problems).length > 0)
            return;

        own.sent = own.writable.reduce((sent, draft) => Object.assign(sent, {
                [draft.name]: JSON.stringify(draft)
            }), {});
        Own.write(own.app, own.entry, [own.target.path, ...own.files.filter(file => file !== own.target.path)], fields);
    }

    // What was typed since the review stays.
    function dropWritten(): void {
        const written = own.ownFiles.written;

        for (const draft of own.drafts.filter(draft => written.includes(draft.name) && own.sent[draft.name] === JSON.stringify(draft)))
            own.written(draft.name);
    }

    visible: own.place !== null
    spacing: Kirigami.Units.smallSpacing

    onWantedChanged: Qt.callLater(own.look)
    onLandedChanged: if (own.landed)
        own.dropWritten()
    onStageChanged: if (own.stage === "done" && own.ownFiles.written.includes(own.entry))
        own.removed()
    Component.onCompleted: Qt.callLater(own.look)

    Flow {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        LabelButton {
            objectName: "writeEntry"
            text: qsTr("Write to My File…")
            icon.name: "document-save"
            enabled: own.writable.length > 0

            onClicked: own.write()
        }

        FilterPicker {
            objectName: "ownFilePicker"
            width: Math.min(implicitWidth, parent.width)
            visible: own.place !== null && own.place.files.length > 1
            options: (own.place?.files ?? []).map(file => ({
                        value: file.path,
                        label: file.name,
                        hint: file.refusal
                    }))
            currentValue: own.target?.path ?? ""
            purpose: qsTr("File for options that are not set yet")

            onPicked: value => own.picked = value
        }

        RemoveOwnButton {
            place: own.place

            onClicked: removal.ask(own.entry, own.place)
        }
    }

    EntryHint {
        objectName: "writeRefusals"
        text: own.typed.filter(each => each.refusal.length > 0).map(each => (each.draft.name.slice(own.entry.length + 1) || each.draft.name) + ": " + each.refusal).join("\n")
    }

    EntryHint {
        objectName: "removalRefusal"
        text: own.place?.removal ?? ""
    }

    RemoveOwnDialog {
        id: removal

        app: own.app
        parentName: own.parentName
    }
}
