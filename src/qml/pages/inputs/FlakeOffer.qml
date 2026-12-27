pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "known.js" as Known

ColumnLayout {
    id: view

    required property var app
    required property var offer
    property string name: view.offer.name
    property var follows: view.offer.follows.filter(input => input === "nixpkgs")
    readonly property alias modules: chooser.chosen
    readonly property var others: Known.others(view.offer.outputs)

    function follow(input: string, on: bool): void {
        const others = view.follows.filter(each => each !== input);
        view.follows = on ? others.concat([input]) : others;
    }

    spacing: Kirigami.Units.smallSpacing

    SectionHeading {
        text: qsTr("What It Offers")
    }

    Controls.Label {
        objectName: "offerDescription"
        Layout.fillWidth: true
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        text: view.offer.description.length > 0 ? view.offer.description : qsTr("The flake has no description.")
    }

    Controls.Label {
        Layout.fillWidth: true
        visible: text.length > 0
        opacity: 0.75
        wrapMode: Text.Wrap
        text: Helpers.hasDate(view.offer.last_modified) ? qsTr("Last change: %1").arg(Helpers.dateWithAge(view.offer.last_modified)) : ""
    }

    Controls.Label {
        Layout.fillWidth: true
        opacity: 0.75
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        text: view.offer.inputs.length > 0 ? qsTr("Its own inputs: %1").arg(view.offer.inputs.join(", ")) : qsTr("It has no inputs of its own.")
    }

    Repeater {
        model: view.others

        delegate: Controls.Label {
            id: other

            required property var modelData
            readonly property string names: other.modelData.names.slice(0, 12).join(", ") + (other.modelData.names.length > 12 ? ", …" : "")

            Layout.fillWidth: true
            opacity: 0.75
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: Helpers.fill(other.modelData.kind === "overlays" ? qsTr("Overlays (%1): %2") : qsTr("Packages for this machine (%1): %2"), Helpers.count(other.modelData.names.length), other.names)
        }
    }

    Controls.Label {
        Layout.fillWidth: true
        visible: view.offer.unread.length > 0
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        color: Kirigami.Theme.neutralTextColor
        text: qsTr("Cannot be read without building something: %1").arg(view.offer.unread.join(", "))
    }

    FieldLabel {
        text: qsTr("Name of the input")
        term: "input"
    }

    Controls.TextField {
        id: nameField

        objectName: "inputName"
        Layout.fillWidth: true
        text: view.name
        Accessible.name: qsTr("Name of the input")

        onTextEdited: view.name = nameField.text.trim()

        FieldMenu {
            target: nameField
        }
    }

    SectionHeading {
        visible: view.offer.follows.length > 0
        text: qsTr("Use Your Own Inputs")
        term: "follows"
    }

    Repeater {
        model: view.offer.follows

        delegate: CheckBox {
            id: followed

            required property string modelData

            objectName: "followChoice"
            Layout.fillWidth: true
            text: qsTr("Its %1 follows yours").arg(followed.modelData)
            checked: view.follows.includes(followed.modelData)

            onToggled: view.follow(followed.modelData, followed.checked)
        }
    }

    Controls.Label {
        Layout.fillWidth: true
        visible: view.offer.follows.length > 0
        opacity: 0.75
        wrapMode: Text.Wrap
        text: qsTr("This saves a second copy, but the binary cache of the project no longer fits, so this machine builds its packages.")
    }

    ModuleChooser {
        id: chooser

        objectName: "moduleChooser"
        Layout.fillWidth: true
        visible: chooser.modules.length > 0
        modules: Known.modules(view.offer.outputs, view.app.systemModel.kind)
    }
}
