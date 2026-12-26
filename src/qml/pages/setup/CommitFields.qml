pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

ColumnLayout {
    id: fields

    required property bool autoCommit

    signal autoCommitChosen(bool checked)

    spacing: Kirigami.Units.smallSpacing

    Controls.CheckBox {
        id: commitBox

        text: qsTr("Commit the changes on apply")
        checked: fields.autoCommit

        onToggled: fields.autoCommitChosen(commitBox.checked)
    }

    Controls.Label {
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        font: Kirigami.Theme.smallFont
        opacity: 0.75
        textFormat: Text.PlainText
        text: qsTr("Commits the flake after every successful apply, in a new git repository if it has none. You can change this later in Settings.")
    }
}
