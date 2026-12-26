pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.syntaxhighlighting

import "../../components"

SettingsSection {
    id: section

    required property var settingsModel
    required property string desktopHighlightTheme
    required property string highlightTheme
    readonly property real labelWidth: Math.max(themeLabel.implicitWidth, previewLabel.implicitWidth)

    SectionHeading {
        Layout.columnSpan: section.columns
        Layout.topMargin: 0
        text: qsTr("Code Highlighting")
    }

    FieldLabel {
        id: themeLabel

        Layout.minimumWidth: section.labelColumnWidth
        text: qsTr("Theme:")
    }

    FilterPicker {
        purpose: themeLabel.text
        Layout.minimumWidth: Kirigami.Units.gridUnit * 14
        options: [
            {
                value: "",
                label: section.desktopHighlightTheme.length > 0 ? qsTr("Automatic (%1, from your desktop theme)").arg(section.desktopHighlightTheme) : qsTr("Automatic (follow the colour scheme)")
            }
        ].concat(Repository.themes.map(theme => ({
                    value: theme.name,
                    label: theme.translatedName
                })))
        currentValue: Repository.themes.some(theme => theme.name === section.settingsModel.highlight_theme) ? section.settingsModel.highlight_theme : ""

        onPicked: value => section.settingsModel.set_highlight_theme(value)
    }

    FieldLabel {
        id: previewLabel

        Layout.minimumWidth: section.labelColumnWidth
        text: qsTr("Preview:")
    }

    CodeBlock {
        Layout.fillWidth: true
        themeName: section.highlightTheme
        // drakeflake-lint: allow(no-untranslated-text) Nix sample code, not prose.
        text: "# A comment\nservices.openssh = {\n  enable = true;\n  ports = [ 22 ];\n  settings.PermitRootLogin = \"no\";\n};"
    }
}
