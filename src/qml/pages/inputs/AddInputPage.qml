pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "known.js" as Known

Kirigami.ScrollablePage {
    id: page

    required property var app
    // Filled in for the user, who still decides whether to read it.
    property string reference: ""
    readonly property var inputsModel: page.app.inputsModel
    readonly property var adding: page.inputsModel.adding
    // The model sends an equal copy with every change, which would reset the choices below.
    property var offer: null
    property string asked: ""
    // Another address in the field would name a flake that nobody has read.
    readonly property bool offered: page.offer !== null && page.asked === referenceField.text.trim()
    readonly property bool reading: page.adding.running && !page.adding.offer

    signal reviewRequested

    function read(reference: string): void {
        page.asked = reference.trim();

        if (page.asked.length > 0)
            page.inputsModel.look_up_flake(page.asked);
    }

    function review(): void {
        const view = offerLoader.item as FlakeOffer;

        page.inputsModel.plan_input({
            name: view.name,
            follows: view.follows,
            modules: view.modules
        });
        page.reviewRequested();
    }

    title: qsTr("Add Input")

    actions: [
        Kirigami.Action {
            objectName: "reviewInput"
            text: qsTr("Review…")
            icon.name: "document-preview"
            visible: page.offered
            enabled: !page.adding.running && !page.app.systemModel.running
            tooltip: qsTr("Show the change of flake.nix before it is written")

            onTriggered: page.review()
        },
        Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: {
                page.inputsModel.stop_adding();
                page.app.pageStack.removePage(page);
            }
        }
    ]

    onAddingChanged: {
        if (JSON.stringify(page.adding.offer) !== JSON.stringify(page.offer))
            page.offer = page.adding.offer;
    }
    Component.onCompleted: {
        page.inputsModel.stop_adding();
        referenceField.forceActiveFocus();
    }

    ColumnLayout {
        spacing: Kirigami.Units.smallSpacing

        Controls.Label {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: qsTr("Reading a flake runs code of its authors in the Nix evaluator. That happens only when you press Read. Nothing is built, and the Nix settings the flake asks for are not used.")
        }

        FilterPicker {
            objectName: "knownFlakes"
            Layout.fillWidth: true
            enabled: !page.adding.running
            options: Known.flakes()
            currentValue: referenceField.text
            displayText: qsTr("Known Flakes")
            purpose: qsTr("Known Flakes")

            onPicked: value => referenceField.text = value
        }

        FieldLabel {
            text: qsTr("Address of the flake")
            term: "flake"
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            Controls.TextField {
                id: referenceField

                objectName: "flakeReference"
                Layout.fillWidth: true
                enabled: !page.adding.running
                text: page.reference
                placeholderText: qsTr("github:owner/repo or the address of its page")
                Accessible.name: qsTr("Address of the flake")

                onAccepted: page.read(referenceField.text)

                FieldMenu {
                    target: referenceField
                }
            }

            LabelButton {
                objectName: "readFlake"
                text: page.reading ? qsTr("Cancel") : qsTr("Read")
                icon.name: page.reading ? "process-stop" : "download"
                enabled: page.reading || (!page.adding.running && referenceField.text.trim().length > 0)

                onClicked: {
                    if (page.reading)
                        page.inputsModel.stop_adding();
                    else
                        page.read(referenceField.text);
                }
            }
        }

        ErrorMessage {
            objectName: "readError"
            Layout.fillWidth: true
            problem: page.adding.offer ? "" : page.adding.error
        }

        LoadingMessage {
            objectName: "readingFlake"
            Layout.fillWidth: true
            Layout.topMargin: Kirigami.Units.gridUnit * 2
            visible: page.reading
            text: qsTr("Reading the flake…")
            explanation: qsTr("Nix downloads it and lists what it offers. It gives up after two minutes.")
        }

        Loader {
            id: offerLoader

            Layout.fillWidth: true
            active: page.offer !== null
            visible: page.offered

            sourceComponent: FlakeOffer {
                app: page.app
                offer: page.offer
            }
        }
    }
}
