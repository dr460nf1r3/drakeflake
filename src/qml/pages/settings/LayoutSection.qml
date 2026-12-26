pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

SettingsSection {
    id: section

    required property var settingsModel
    readonly property real labelWidth: Math.max(layoutLabel.implicitWidth, rulesLabel.implicitWidth)

    SectionHeading {
        Layout.columnSpan: section.columns
        text: qsTr("Generated Files")
    }

    FieldLabel {
        id: layoutLabel

        Layout.minimumWidth: section.labelColumnWidth
        text: qsTr("File layout:")
    }

    FilterPicker {
        id: layoutBox

        readonly property string saved: section.settingsModel.layout_mode

        objectName: "settingsLayout"
        options: [
            {
                value: "area-module",
                label: qsTr("Area and module (services/openssh.nix)")
            },
            {
                value: "area",
                label: qsTr("By area (services.nix)")
            },
            {
                value: "single",
                label: qsTr("Single file")
            }
        ]
        purpose: layoutLabel.text

        // Not bound: the choice stays an unsaved edit until "Save Layout" or a layout saved elsewhere.
        onSavedChanged: layoutBox.currentValue = layoutBox.saved
        onPicked: value => layoutBox.currentValue = value
    }

    FieldLabel {
        id: rulesLabel

        Layout.minimumWidth: section.labelColumnWidth
        text: qsTr("Custom rules:")
    }

    MultiLineField {
        id: rulesField

        readonly property string saved: section.settingsModel.layout_rules

        objectName: "settingsRules"
        purpose: rulesLabel.text
        Layout.fillWidth: true
        Layout.minimumWidth: Kirigami.Units.gridUnit * 14
        font.family: Kirigami.Theme.fixedWidthFont.family
        // drakeflake-lint: allow(no-untranslated-text) Nix sample code, not prose.
        placeholderText: "services.openssh = remote-access.nix\nenvironment.systemPackages = apps.nix"

        // Not bound: a binding would overwrite the user's unsaved edits.
        onSavedChanged: rulesField.text = rulesField.saved
    }

    Item {
    }

    Controls.Label {
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        font: Kirigami.Theme.smallFont
        opacity: 0.75
        text: qsTr("One rule per line: settings under the prefix go into that file (in the folder next to the output file). Rules win over the layout. The longest matching prefix applies. Home Manager settings use the same layout inside home-manager/<user>/.")
    }

    Item {
    }

    RowLayout {
        Layout.fillWidth: true

        LabelButton {
            text: qsTr("Save Layout")
            icon.name: "document-save"

            onClicked: layoutError.problem = section.settingsModel.set_layout(layoutBox.currentValue, rulesField.text)
        }

        ErrorMessage {
            id: layoutError

            Layout.fillWidth: true
        }
    }
}
