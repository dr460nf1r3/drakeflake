pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

// Packages that could take the place of one, or any package by a search.
ColumnLayout {
    id: choice

    required property var packages
    property var suggestions: []
    property string attr: ""
    property string query: ""
    property string foundNote: qsTr("Any package can be chosen. Most do not fit.")
    property string emptyNote: qsTr("Nothing similar was found. Search for a package.")
    readonly property var shown: choice.query.length > 0 ? choice.packages.top(choice.query, 12).rows : choice.suggestions

    signal picked(string attr)

    function reset(): void {
        searchField.text = "";
        choice.query = "";
    }

    spacing: Kirigami.Units.smallSpacing

    DebouncedSearchField {
        id: searchField

        Layout.fillWidth: true
        placeholderText: qsTr("Search all packages…")
        Accessible.name: qsTr("Search all packages")

        onQueryCommitted: query => choice.query = query.trim()
    }

    Controls.Label {
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        font: Kirigami.Theme.smallFont
        opacity: 0.75
        text: {
            if (choice.query.length > 0)
                return choice.shown.length > 0 ? choice.foundNote : qsTr("No package with this name");

            return choice.shown.length > 0 ? qsTr("These could fit. Nobody promises that the package builds with them. Test Build tells you.") : choice.emptyNote;
        }
    }

    Repeater {
        model: choice.shown

        delegate: Controls.ItemDelegate {
            id: entry

            required property var modelData

            objectName: "packageChoice"
            Layout.fillWidth: true
            focusPolicy: Qt.StrongFocus
            highlighted: entry.modelData.attr === choice.attr
            Accessible.name: entry.modelData.attr

            contentItem: RowLayout {
                spacing: Kirigami.Units.largeSpacing

                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 0

                    Controls.Label {
                        Layout.fillWidth: true
                        textFormat: Text.PlainText
                        elide: Text.ElideRight
                        font.bold: true
                        text: (entry.modelData.attr + " " + entry.modelData.version).trim()
                        color: entry.highlighted ? Kirigami.Theme.highlightedTextColor : Kirigami.Theme.textColor
                    }

                    Controls.Label {
                        Layout.fillWidth: true
                        visible: text.length > 0
                        textFormat: Text.PlainText
                        elide: Text.ElideRight
                        font: Kirigami.Theme.smallFont
                        text: entry.modelData.description
                        color: entry.highlighted ? Kirigami.Theme.highlightedTextColor : Kirigami.Theme.textColor
                    }
                }

                Tag {
                    visible: entry.modelData.current === true
                    text: qsTr("used by nixpkgs")
                    tone: "positive"
                }

                Tag {
                    visible: entry.modelData.other_project === true
                    text: qsTr("another project")
                    tone: "warning"
                }
            }

            onClicked: choice.picked(entry.modelData.attr)
            Keys.onReturnPressed: entry.clicked()
            Keys.onEnterPressed: entry.clicked()
        }
    }
}
