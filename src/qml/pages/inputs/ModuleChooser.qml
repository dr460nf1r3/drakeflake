pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

ColumnLayout {
    id: chooser

    // Rows of known.js.
    required property var modules
    property var chosen: []
    property string query: ""
    readonly property int limit: 30
    readonly property var found: {
        const needle = chooser.query.trim().toLowerCase();
        return chooser.modules.filter(module => module.name.toLowerCase().includes(needle));
    }

    function choose(id: string, on: bool): void {
        const others = chooser.chosen.filter(each => each !== id);
        chooser.chosen = on ? others.concat([id]) : others;
    }

    spacing: Kirigami.Units.smallSpacing

    SectionHeading {
        text: chooser.chosen.length > 0 ? qsTr("Modules to Import (%1 chosen)").arg(chooser.chosen.length) : qsTr("Modules to Import")
        term: "module"
    }

    Controls.Label {
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        opacity: 0.75
        text: qsTr("The generated file imports them. Most modules only add options, which you then set on the Options page.")
    }

    SearchField {
        id: filter

        objectName: "moduleFilter"
        Layout.fillWidth: true
        visible: chooser.modules.length > chooser.limit
        placeholderText: qsTr("Filter")

        onTextChanged: chooser.query = filter.text

        FieldMenu {
            target: filter
        }
    }

    Repeater {
        model: chooser.found.slice(0, chooser.limit)

        delegate: Controls.CheckBox {
            id: choice

            required property var modelData

            Layout.fillWidth: true
            text: choice.modelData.home ? qsTr("%1 (for the users of Home Manager)").arg(choice.modelData.name) : choice.modelData.name
            checked: chooser.chosen.includes(choice.modelData.id)

            onToggled: chooser.choose(choice.modelData.id, choice.checked)
        }
    }

    Controls.Label {
        objectName: "moreModules"
        visible: chooser.found.length > chooser.limit
        opacity: 0.75
        font: Kirigami.Theme.smallFont
        text: qsTr("… and %1 more. Type to find them.").arg(chooser.found.length - chooser.limit)
    }
}
