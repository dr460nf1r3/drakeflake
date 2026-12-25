pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../ownfiles/open.js" as OwnFiles

Kirigami.ScrollablePage {
    id: page

    required property var app
    required property string attr
    required property bool adding
    readonly property var checkup: page.app.checkupModel
    readonly property var lists: page.checkup.own_files.lists
    readonly property bool written: OwnFiles.isWritten(page.checkup.own_files.outcome.state)

    title: page.adding ? qsTr("Add to My File") : qsTr("Remove from My File")

    actions: Kirigami.Action {
        text: qsTr("Close")
        icon.name: "dialog-close"
        displayHint: Kirigami.DisplayHint.IconOnly

        onTriggered: page.app.pageStack.removePage(page)
    }

    onWrittenChanged: if (page.written)
        page.app.pageStack.removePage(page)

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Kirigami.Heading {
            Layout.fillWidth: true
            level: 2
            textFormat: Text.PlainText
            wrapMode: Text.WrapAnywhere
            text: page.attr
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: page.lists.places.length > 0
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: Helpers.fill(page.adding ? qsTr("These files belong to the configuration of %1. The package goes into the one you choose. The change is shown first.") : qsTr("These files install the package in the configuration of %1. The change is shown first."), page.app.systemModel.host)
        }

        LoadingMessage {
            objectName: "listsPlaceholder"
            Layout.fillWidth: true
            Layout.topMargin: Kirigami.Units.gridUnit * 4
            visible: page.lists.places.length === 0
            busy: page.lists.looking
            icon.name: {
                if (page.lists.looking)
                    return "";

                return page.lists.error.length > 0 ? "data-error" : "document-open";
            }
            text: {
                if (page.lists.looking)
                    return qsTr("Looking for package lists…");

                if (page.lists.error.length > 0)
                    return qsTr("The package lists cannot be read");

                return page.adding ? qsTr("The host imports no file of yours") : qsTr("No file of yours lists this package");
            }
            explanation: {
                if (page.lists.looking)
                    return "";

                if (page.lists.error.length > 0)
                    return Helpers.richText(page.lists.error);

                if (page.adding)
                    return "";

                return page.lists.elsewhere.length > 0 ? qsTr("Something else installs it.") : qsTr("A file of yours can install a changed version, for example with an override.");
            }
        }

        Repeater {
            model: page.lists.places

            delegate: ColumnLayout {
                id: place

                required property var modelData

                Layout.fillWidth: true
                spacing: 0

                LabelButton {
                    objectName: "listPlace"
                    Layout.fillWidth: true
                    Layout.maximumWidth: Math.ceil(implicitWidth)
                    enabled: place.modelData.refusal.length === 0
                    text: place.modelData.fresh ? Helpers.fill(qsTr("New List in %1"), place.modelData.file) : place.modelData.file
                    icon.name: "document-open"

                    onClicked: {
                        page.checkup.plan_list(place.modelData.option, place.modelData.file);
                        OwnFiles.review(page.app);
                    }
                }

                Controls.Label {
                    objectName: "listOption"
                    Layout.fillWidth: true
                    textFormat: Text.PlainText
                    wrapMode: Text.Wrap
                    opacity: 0.75
                    font: Kirigami.Theme.smallFont
                    text: place.modelData.refusal.length > 0 ? place.modelData.option + "\n" + place.modelData.refusal : place.modelData.option
                }
            }
        }

        Repeater {
            model: page.lists.elsewhere

            delegate: Controls.Label {
                required property var modelData

                objectName: "listElsewhere"
                Layout.fillWidth: true
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                opacity: 0.75
                text: Helpers.fill(qsTr("Listed in %1 by %2"), modelData.option, modelData.file)
            }
        }
    }
}
