pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

// Names and values for `--nix-option`.
ColumnLayout {
    id: editor

    // { name, value } per row.
    property var rows: []
    // Starts the object names of the fields.
    required property string prefix

    signal edited(var rows)

    function setField(index: int, field: string, text: string): void {
        const next = editor.rows.map(row => Object.assign({}, row));
        next[index][field] = text;
        editor.edited(next);
    }

    spacing: Kirigami.Units.smallSpacing

    Repeater {
        // The count, so typing in a row does not rebuild the rows and drop the focus.
        model: editor.rows.length

        delegate: RowLayout {
            id: nixRow

            required property int index

            spacing: Kirigami.Units.smallSpacing

            Controls.TextField {
                id: nameField

                objectName: editor.prefix + "Name_" + nixRow.index
                Layout.preferredWidth: Kirigami.Units.gridUnit * 10
                text: editor.rows[nixRow.index]?.name ?? ""
                placeholderText: qsTr("name")
                Accessible.name: qsTr("Nix option name")

                onTextEdited: editor.setField(nixRow.index, "name", nameField.text)
            }

            Controls.TextField {
                id: valueField

                objectName: editor.prefix + "Value_" + nixRow.index
                Layout.fillWidth: true
                text: editor.rows[nixRow.index]?.value ?? ""
                placeholderText: qsTr("value")
                Accessible.name: qsTr("Nix option value")

                onTextEdited: editor.setField(nixRow.index, "value", valueField.text)
            }

            IconButton {
                text: qsTr("Remove this Nix option")
                icon.name: "list-remove"

                onClicked: editor.edited(editor.rows.filter((row, at) => at !== nixRow.index))
            }
        }
    }

    LabelButton {
        objectName: editor.prefix + "Add"
        text: qsTr("Add Nix Option")
        icon.name: "list-add"

        onClicked: editor.edited(editor.rows.concat([
            {
                name: "",
                value: ""
            }
        ]))
    }
}
