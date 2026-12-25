pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

Kirigami.Dialog {
    id: sheet

    required property var app
    readonly property var inputsModel: sheet.app.inputsModel
    readonly property var caches: sheet.inputsModel.caches
    readonly property string address: addressField.text.trim()
    readonly property bool isName: /^[a-z0-9-]{1,50}$/.test(sheet.address)
    readonly property var cachix: sheet.caches.cachix
    // Later answers of the model must not replace what was typed since.
    property bool waiting: false
    property string error: ""

    function openFor(address: string, key: string): void {
        sheet.fill(address, key);
        sheet.open();
    }

    function fill(address: string, key: string): void {
        sheet.waiting = false;
        sheet.error = "";
        addressField.text = address;
        keyField.text = key;
    }

    function lookUp(): void {
        sheet.error = "";
        sheet.waiting = true;
        sheet.inputsModel.look_up_cachix(sheet.address);
    }

    function stage(): void {
        sheet.error = sheet.app.changeModel.stage_cache(sheet.address, keyField.text);

        if (sheet.error.length > 0)
            return;

        sheet.close();
        sheet.app.showPassiveNotification(qsTr("The cache is staged. It works after you apply the changes."), "long", qsTr("Show Changes"), () => sheet.app.showSection("changes"));
    }

    objectName: "addCacheSheet"
    title: qsTr("Add Cache")
    preferredWidth: Kirigami.Units.gridUnit * 34
    padding: Kirigami.Units.largeSpacing
    standardButtons: Kirigami.Dialog.NoButton

    customFooterActions: [
        // One action for both, because hiding one makes Kirigami build all buttons again, and Breeze logs an error for each.
        Kirigami.Action {
            objectName: sheet.isName ? "lookUpCache" : "stageCache"
            text: sheet.isName ? qsTr("Look Up") : qsTr("Stage")
            icon.name: sheet.isName ? "search" : "list-add"
            enabled: sheet.isName ? !sheet.caches.looking : sheet.address.length > 0 && keyField.text.trim().length > 0

            onTriggered: sheet.isName ? sheet.lookUp() : sheet.stage()
        },
        Kirigami.Action {
            text: qsTr("Cancel")
            icon.name: "dialog-cancel"

            onTriggered: sheet.close()
        }
    ]

    onCachixChanged: {
        if (sheet.waiting && sheet.cachix)
            sheet.fill(sheet.cachix.address, sheet.cachix.keys.join(" "));
    }
    onClosed: sheet.inputsModel.look_up_cachix("")

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Kirigami.InlineMessage {
            objectName: "cacheWarning"
            Layout.fillWidth: true
            visible: true
            type: Kirigami.MessageType.Warning
            text: qsTr("Whoever holds the key of a cache can put any program on this machine, including programs that run as root. Only add a cache whose owner you trust with that.")
        }

        FilterPicker {
            objectName: "knownCaches"
            Layout.fillWidth: true
            options: sheet.caches.known.map(cache => ({
                        label: cache.name,
                        value: cache.address,
                        hint: cache.address
                    }))
            currentValue: sheet.address
            displayText: qsTr("Known Caches")
            purpose: qsTr("Known Caches")

            onPicked: value => sheet.fill(value, sheet.caches.known.find(cache => cache.address === value).key)
        }

        FieldLabel {
            text: qsTr("Address, or the name of a cache on Cachix")
        }

        Controls.TextField {
            id: addressField

            objectName: "newCacheAddress"
            Layout.fillWidth: true
            Layout.preferredWidth: Kirigami.Units.gridUnit * 34
            placeholderText: qsTr("https://cache.example.org or nix-community")
            Accessible.name: qsTr("Address, or the name of a cache on Cachix")

            onTextEdited: sheet.waiting = false
            onAccepted: {
                if (sheet.isName)
                    sheet.lookUp();
            }

            FieldMenu {
                target: addressField
            }
        }

        FieldLabel {
            text: qsTr("Public key")
        }

        Controls.TextField {
            id: keyField

            objectName: "newCacheKey"
            Layout.fillWidth: true
            enabled: !sheet.isName
            placeholderText: sheet.isName ? qsTr("Look Up asks Cachix for the key.") : qsTr("The project that runs the cache publishes it.")
            Accessible.name: qsTr("Public key")

            onTextEdited: sheet.waiting = false

            FieldMenu {
                target: keyField
            }
        }

        ErrorMessage {
            objectName: "cacheError"
            Layout.fillWidth: true
            problem: sheet.error.length > 0 ? sheet.error : sheet.waiting ? sheet.caches.cachix_error : ""
        }

        Controls.Label {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            opacity: 0.75
            text: qsTr("A new cache only works after one apply. The build of that apply does not use it yet.")
        }
    }
}
