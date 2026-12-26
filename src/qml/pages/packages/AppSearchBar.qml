pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

ColumnLayout {
    id: bar

    required property AppsView apps

    function focusSearch(): void {
        searchField.forceActiveFocus();
    }

    spacing: Kirigami.Units.smallSpacing

    DebouncedSearchField {
        id: searchField

        objectName: "appSearch"
        Layout.fillWidth: true
        visible: bar.apps.ready
        placeholderText: qsTr("Search %1 apps…").arg(Helpers.count(bar.apps.catalog.count))

        onQueryCommitted: query => bar.apps.query = query
    }

    RowLayout {
        Layout.fillWidth: true
        visible: bar.apps.ready
        spacing: Kirigami.Units.largeSpacing

        FilterPicker {
            objectName: "appCategory"
            currentValue: bar.apps.category
            options: [
                {
                    label: qsTr("All categories"),
                    value: ""
                },
                {
                    label: qsTr("Audio"),
                    value: "audio"
                },
                {
                    label: qsTr("Chat"),
                    value: "chat"
                },
                {
                    label: qsTr("Development"),
                    value: "development"
                },
                {
                    label: qsTr("Education"),
                    value: "education"
                },
                {
                    label: qsTr("Games"),
                    value: "games"
                },
                {
                    label: qsTr("Graphics"),
                    value: "graphics"
                },
                {
                    label: qsTr("Internet"),
                    value: "internet"
                },
                {
                    label: qsTr("Office"),
                    value: "office"
                },
                {
                    label: qsTr("Science"),
                    value: "science"
                },
                {
                    label: qsTr("System"),
                    value: "system"
                },
                {
                    label: qsTr("Utilities"),
                    value: "utilities"
                },
                {
                    label: qsTr("Video"),
                    value: "video"
                }
            ]
            purpose: qsTr("Category")
            filterPlaceholder: qsTr("Filter categories")

            onPicked: value => bar.apps.category = value
        }

        Controls.Label {
            objectName: "appCount"
            Layout.fillWidth: true
            horizontalAlignment: Text.AlignRight
            elide: Text.ElideRight
            opacity: 0.75
            font: Kirigami.Theme.smallFont
            textFormat: Text.PlainText
            text: bar.apps.rows.length === 1 ? qsTr("1 app") : qsTr("%1 apps").arg(Helpers.count(bar.apps.rows.length))
        }
    }

    Kirigami.InlineMessage {
        objectName: "appsError"
        Layout.fillWidth: true
        visible: bar.apps.catalog.error.length > 0
        type: Kirigami.MessageType.Error
        text: Helpers.richText(bar.apps.catalog.error)

        // The built-in close button writes `visible` and ends its binding.
        actions: [
            Kirigami.Action {
                text: qsTr("Dismiss")
                icon.name: "dialog-close"
                displayHint: Kirigami.DisplayHint.IconOnly

                onTriggered: bar.apps.catalog.dismiss_error()
            }
        ]
    }
}
