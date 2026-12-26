pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../main/helpers.js" as Helpers
import "../../main/kinds.js" as Kinds

// How the items of a list are typed, and which ones are there without them.
ColumnLayout {
    id: note

    required property var info
    // What `field_start` answers for the shown priority.
    required property var start
    required property string text
    property bool typed: true
    readonly property int few: 8
    readonly property bool isList: note.info.kind === Kinds.editorList
    readonly property list<string> others: note.start.adds ? note.start.others : []
    readonly property list<string> repeated: {
        if (!note.typed || !note.isList)
            return [];
        const items = note.text.split(note.start.byWords ? /[\s,]+/ : "\n");
        return note.others.filter((item, index, all) => items.includes(item) && all.indexOf(item) === index);
    }

    visible: separator.visible || othersList.visible
    spacing: Kirigami.Units.smallSpacing

    Controls.Label {
        id: separator

        objectName: "itemSeparator"
        Layout.fillWidth: true
        visible: note.isList && note.typed
        wrapMode: Text.Wrap
        font: Kirigami.Theme.smallFont
        opacity: 0.75
        text: note.start.byWords ? qsTr("Items are separated by spaces.") : qsTr("One item per line.")
    }

    Controls.Label {
        objectName: "defaultNote"
        Layout.fillWidth: true
        visible: note.isList && note.start.fromDefault
        wrapMode: Text.Wrap
        font: Kirigami.Theme.smallFont
        opacity: 0.75
        text: qsTr("The field starts with the current items, because a default no longer applies once you set the option.")
    }

    Controls.Label {
        objectName: "repeatedItems"
        Layout.fillWidth: true
        visible: note.repeated.length > 0
        wrapMode: Text.Wrap
        textFormat: Text.PlainText
        font: Kirigami.Theme.smallFont
        color: Kirigami.Theme.neutralTextColor
        text: Helpers.fill(qsTr("Already set, and would be there twice: %1"), note.repeated.join(", "))
    }

    ColumnLayout {
        id: othersList

        Layout.fillWidth: true
        visible: note.others.length > 0
        spacing: 0

        Controls.Label {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            text: qsTr("Already set, and kept:")
        }

        Controls.Label {
            objectName: "otherItems"
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            textFormat: Text.PlainText
            font.family: Kirigami.Theme.fixedWidthFont.family
            text: note.others.slice(0, note.few).join(note.start.byWords ? " " : "\n")
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: note.others.length > note.few
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            text: qsTr("… and %1 more").arg(note.others.length - note.few)
        }
    }
}
