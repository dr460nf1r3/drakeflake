pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

// Which binary caches have the packages this machine builds.
ColumnLayout {
    id: view

    required property var app
    // Empty for what the last update preview has to build.
    property var paths: []
    // The answer belongs to the page that asked, and the model keeps only one.
    property bool asked: false
    readonly property var caches: view.app.inputsModel.caches
    readonly property var holders: view.asked && !view.caches.asking ? view.caches.holders : null
    readonly property bool answered: !!view.holders && view.holders.error.length === 0
    readonly property var found: {
        if (!view.answered)
            return [];

        const byCache = {};

        for (const name of Object.keys(view.holders.found)) {
            for (const cache of view.holders.found[name]) {
                byCache[cache.address] = byCache[cache.address] || Object.assign({
                    packages: []
                }, cache);
                byCache[cache.address].packages.push(name);
            }
        }

        return Object.values(byCache);
    }

    function ask(): void {
        view.asked = true;
        view.app.inputsModel.who_has(view.paths);
    }

    spacing: Kirigami.Units.smallSpacing

    RowLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.largeSpacing

        Controls.Label {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            opacity: 0.75
            text: qsTr("Asks your binary caches and the known ones for these packages. The servers see the hashes of the packages.")
        }

        Controls.BusyIndicator {
            Layout.preferredWidth: Kirigami.Units.iconSizes.small
            Layout.preferredHeight: Kirigami.Units.iconSizes.small
            visible: running
            running: view.asked && view.caches.asking
        }

        LabelButton {
            objectName: "whoHasIt"
            text: qsTr("Check Binary Caches")
            icon.name: "internet-services"
            enabled: !view.caches.asking

            onClicked: view.ask()
        }
    }

    ErrorMessage {
        objectName: "whoHasItError"
        Layout.fillWidth: true
        problem: view.holders ? view.holders.error : ""
    }

    Repeater {
        model: view.found

        delegate: RowLayout {
            id: holder

            required property var modelData

            objectName: "holder"
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            Controls.Label {
                objectName: "holderText"
                Layout.fillWidth: true
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                text: Helpers.fill(qsTr("In %1: %2"), holder.modelData.name, holder.modelData.packages.join(", "))
            }

            LabelButton {
                objectName: "addHolder"
                visible: !holder.modelData.configured && holder.modelData.key.length > 0 && view.caches.enabled
                text: qsTr("Add Cache…")
                icon.name: "list-add"

                onClicked: sheet.openFor(holder.modelData.address, holder.modelData.key)
            }
        }
    }

    Controls.Label {
        objectName: "whoHasItSummary"
        Layout.fillWidth: true
        visible: view.answered
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        text: {
            if (!view.answered)
                return "";

            const parts = [];

            if (view.holders.packages === 0)
                parts.push(qsTr("There is no package to ask for."));
            else if (view.found.length === 0)
                parts.push(qsTr("No cache has one of these packages."));

            if (view.holders.left_out > 0)
                parts.push(qsTr("Only the first %1 packages were asked for.").arg(view.holders.packages));

            if (view.holders.silent.length > 0)
                parts.push(Helpers.fill(qsTr("No full answer from %1."), view.holders.silent.join(", ")));

            if (view.holders.unasked.length > 0)
                parts.push(Helpers.fill(qsTr("Only caches with an https:// address can be asked, so %1 was left out."), view.holders.unasked.join(", ")));

            if (view.found.some(cache => cache.configured))
                parts.push(qsTr("A cache you already have can get a package after this machine built it."));

            return parts.join(" ");
        }
    }

    AddCacheSheet {
        id: sheet

        app: view.app
    }
}
