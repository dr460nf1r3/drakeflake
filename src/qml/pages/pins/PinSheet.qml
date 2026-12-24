pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "sources.js" as Sources

// Takes a package from a pull request or from a channel. What GitHub sends is a stranger's text.
Kirigami.Dialog {
    id: sheet

    required property var pins
    property bool darwin: false
    // Null for a package from a channel.
    property var pull: null
    property var suggested: null
    property string attr: ""
    property string choice: ""
    readonly property var options: Sources.choices(new Date(), sheet.darwin)
    readonly property string source: sheet.pull ? "pull:" + sheet.pull.number : Sources.keyOf(sheet.choice, otherField.text)
    readonly property bool looking: sheet.pins.job === "look-up"
    readonly property bool idle: sheet.pins.job.length === 0
    readonly property var found: sheet.pins.found
    readonly property bool canLookUp: sheet.idle && sheet.attr.trim().length > 0 && sheet.source.length > 0
    readonly property var names: sheet.pull && sheet.suggested && sheet.suggested.number === sheet.pull.number ? sheet.suggested.names : []

    signal staged(string attr)

    function showPackage(attr: string): void {
        sheet.pull = null;
        sheet.openFor(attr);
    }

    function showPull(pull: var): void {
        sheet.pull = pull;
        sheet.openFor("");
        attrField.forceActiveFocus();
    }

    function openFor(attr: string): void {
        sheet.pins.forget();
        sheet.attr = attr;
        sheet.choice = sheet.options[0].value;
        otherField.text = "";
        noteField.text = "";
        sheet.open();
    }

    function setAttr(attr: string): void {
        sheet.attr = attr;
        sheet.pins.forget();
    }

    function lookUp(): void {
        if (sheet.canLookUp)
            sheet.pins.look_up(sheet.attr, sheet.source);
    }

    function stage(): void {
        const attr = sheet.found.attr;
        sheet.pins.take(noteField.text);
        sheet.staged(attr);
        sheet.close();
    }

    objectName: "pinSheet"
    title: sheet.pull ? qsTr("Use a Package From nixpkgs #%1").arg(sheet.pull.number) : qsTr("Take From Another Channel")
    preferredWidth: Kirigami.Units.gridUnit * 34
    padding: Kirigami.Units.largeSpacing
    standardButtons: Kirigami.Dialog.NoButton

    customFooterActions: [
        Kirigami.Action {
            objectName: "pinLookUp"
            text: qsTr("Look Up")
            icon.name: "search"
            visible: sheet.found === null
            enabled: sheet.canLookUp

            onTriggered: sheet.lookUp()
        },
        Kirigami.Action {
            objectName: "pinStage"
            text: qsTr("Stage")
            icon.name: "list-add"
            visible: sheet.found !== null

            onTriggered: sheet.stage()
        },
        Kirigami.Action {
            text: qsTr("Cancel")
            icon.name: "dialog-cancel"

            onTriggered: sheet.close()
        }
    ]

    onNamesChanged: {
        if (sheet.names.length > 0 && sheet.attr.length === 0)
            sheet.attr = sheet.names[0];
    }
    onClosed: sheet.pins.forget()

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Kirigami.InlineMessage {
            objectName: "pinUnreviewed"
            Layout.fillWidth: true
            visible: sheet.pull !== null && sheet.pull.state !== "merged"
            type: Kirigami.MessageType.Warning
            text: qsTr("This pull request is not merged, so nobody has to have reviewed it. It is code of a stranger that you build and run on this system. Read the changes on GitHub first.")
        }

        Controls.Label {
            Layout.fillWidth: true
            Layout.preferredWidth: Kirigami.Units.gridUnit * 34
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: sheet.pull ? qsTr("Only this package comes from the pull request. It stays at the commit of today until you update it on the Inputs page.") : qsTr("Only %1 comes from there. It stays at the commit of today until you update it on the Inputs page.").arg(sheet.attr)
        }

        FieldLabel {
            visible: sheet.pull !== null
            text: qsTr("Package")
        }

        Controls.TextField {
            id: attrField

            objectName: "pinPackage"
            Layout.fillWidth: true
            visible: sheet.pull !== null
            enabled: sheet.idle
            text: sheet.attr
            placeholderText: qsTr("Name in nixpkgs, such as hello")
            Accessible.name: qsTr("Package")

            onTextEdited: sheet.setAttr(attrField.text)
            onAccepted: sheet.lookUp()
        }

        Flow {
            Layout.fillWidth: true
            visible: sheet.names.length > 1
            spacing: Kirigami.Units.smallSpacing

            Repeater {
                model: sheet.names.slice(0, 12)

                delegate: Controls.Button {
                    id: suggestion

                    required property string modelData

                    objectName: "pinSuggestion"
                    flat: true
                    enabled: sheet.idle
                    text: suggestion.modelData
                    highlighted: suggestion.modelData === sheet.attr

                    onClicked: sheet.setAttr(suggestion.modelData)
                }
            }
        }

        FieldLabel {
            visible: sheet.pull === null
            text: qsTr("Channel")
        }

        FilterPicker {
            objectName: "pinChannel"
            Layout.fillWidth: true
            visible: sheet.pull === null
            enabled: sheet.idle
            options: sheet.options
            currentValue: sheet.choice
            purpose: qsTr("Channel")

            onPicked: value => {
                sheet.choice = value;
                sheet.pins.forget();
            }
        }

        Controls.TextField {
            id: otherField

            objectName: "pinOther"
            Layout.fillWidth: true
            visible: sheet.pull === null && sheet.choice === Sources.other
            enabled: sheet.idle
            placeholderText: qsTr("nixos-26.05 or a full commit hash")
            Accessible.name: qsTr("Channel or revision")

            onTextEdited: sheet.pins.forget()
            onAccepted: sheet.lookUp()
        }

        Kirigami.InlineMessage {
            objectName: "pinFork"
            Layout.fillWidth: true
            visible: otherField.visible && Sources.isRevision(otherField.text)
            type: Kirigami.MessageType.Warning
            text: qsTr("GitHub also answers with commits from forks of nixpkgs. Only use a revision you know.")
        }

        FieldLabel {
            text: qsTr("Note (optional)")
        }

        Controls.TextField {
            id: noteField

            objectName: "pinNote"
            Layout.fillWidth: true
            maximumLength: 200
            placeholderText: qsTr("Why this package comes from there")
            Accessible.name: qsTr("Note")
        }

        RowLayout {
            Layout.fillWidth: true
            visible: sheet.looking
            spacing: Kirigami.Units.largeSpacing

            Controls.BusyIndicator {
                Layout.preferredWidth: Kirigami.Units.iconSizes.small
                Layout.preferredHeight: Kirigami.Units.iconSizes.small
                running: sheet.looking
            }

            Controls.Label {
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                text: qsTr("Reading the package. A new source is a download of about 50 MB.")
            }
        }

        Kirigami.InlineMessage {
            objectName: "pinBusy"
            Layout.fillWidth: true
            visible: !sheet.idle && !sheet.looking
            type: Kirigami.MessageType.Information
            text: qsTr("The app is still checking or reading another source. Wait until it is done.")
        }

        ErrorMessage {
            objectName: "pinError"
            Layout.fillWidth: true
            problem: sheet.pins.failed === "look-up" ? sheet.pins.error : ""
        }

        Kirigami.InlineMessage {
            objectName: "pinFound"
            Layout.fillWidth: true
            visible: sheet.found !== null
            type: Kirigami.MessageType.Positive
            text: {
                if (!sheet.found)
                    return "";

                const version = sheet.found.version.length > 0 ? sheet.found.version : qsTr("unknown version");
                return Helpers.richText(Helpers.fill(qsTr("%1 %2 from %3, commit %4 of %5"), sheet.found.attr, version, sheet.found.label, Helpers.shortRev(sheet.found.rev), Helpers.dateWithAge(sheet.found.date)));
            }
        }
    }
}
