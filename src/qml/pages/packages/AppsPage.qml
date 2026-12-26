pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../../main/kinds.js" as Kinds

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var catalog: page.app.catalogModel
    readonly property int packageCount: page.app.packageModel.size
    property string query: ""
    property string category: ""
    // `state` shares its change signal with the messages, and a new array scrolls to the top.
    readonly property bool ready: page.catalog.state === Kinds.appsReady
    readonly property var rows: {
        void page.catalog.revision;
        return page.ready ? page.catalog.search(page.query, page.category) : [];
    }

    function load(): void {
        page.catalog.load(Qt.locale().uiLanguages);
    }

    function focusSearch(): void {
        searchField.forceActiveFocus();
    }

    title: qsTr("Browse Apps")

    actions: [
        Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: page.app.pageStack.removePage(page)
        }
    ]
    header: SearchHeader {
        clear: page.app.vibrancy
        visible: page.ready

        DebouncedSearchField {
            id: searchField

            objectName: "appSearch"
            Layout.fillWidth: true
            placeholderText: qsTr("Search %1 apps…").arg(Helpers.count(page.catalog.count))

            onQueryCommitted: query => page.query = query
        }

        Flow {
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            FilterPicker {
                id: categoryBox

                objectName: "appCategory"
                currentValue: page.category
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

                onPicked: value => page.category = value
            }

            Controls.Label {
                objectName: "appSummaryLine"
                height: categoryBox.height
                verticalAlignment: Text.AlignVCenter
                opacity: 0.75
                font: Kirigami.Theme.smallFont
                textFormat: Text.PlainText
                text: {
                    const matches = Helpers.matches(page.rows.length);
                    const age = Helpers.dateWithAge(Date.parse(page.catalog.built) / 1000);
                    return age.length > 0 ? qsTr("%1 · list from %2, newer apps are missing").arg(matches).arg(age) : matches;
                }
            }
        }

        Kirigami.InlineMessage {
            objectName: "appsNewer"
            Layout.fillWidth: true
            visible: page.catalog.newer || page.catalog.downloading
            type: Kirigami.MessageType.Information
            text: page.catalog.downloading ? qsTr("Downloading the list of apps…") : qsTr("There is a newer list of apps (about 19 MB).")

            actions: [
                Kirigami.Action {
                    visible: !page.catalog.downloading
                    text: qsTr("Refresh")
                    icon.name: "view-refresh"

                    onTriggered: page.catalog.download()
                }
            ]
        }

        Kirigami.InlineMessage {
            objectName: "appsError"
            Layout.fillWidth: true
            visible: page.catalog.error.length > 0
            type: Kirigami.MessageType.Error
            text: Helpers.richText(page.catalog.error)

            // The built-in close button writes `visible` and ends its binding.
            actions: [
                Kirigami.Action {
                    text: qsTr("Dismiss")
                    icon.name: "dialog-close"
                    displayHint: Kirigami.DisplayHint.IconOnly

                    onTriggered: page.catalog.dismiss_error()
                }
            ]
        }

        PolicyNotice {
            Layout.fillWidth: true
            packages: page.app.packageModel
            changes: page.app.changeModel
        }
    }

    // Apps without a package of this system are left out, so a new index changes the list.
    onPackageCountChanged: page.load()
    Component.onCompleted: page.load()

    GridView {
        id: grid

        readonly property int columns: Math.max(1, Math.floor((grid.width - grid.leftMargin - grid.rightMargin) / (Kirigami.Units.gridUnit * 17)))

        objectName: "appGrid"
        model: page.rows
        currentIndex: -1
        reuseItems: true
        activeFocusOnTab: true
        leftMargin: Kirigami.Units.smallSpacing
        rightMargin: Kirigami.Units.smallSpacing
        topMargin: Kirigami.Units.smallSpacing
        bottomMargin: Kirigami.Units.smallSpacing
        cellWidth: Math.floor((grid.width - grid.leftMargin - grid.rightMargin) / grid.columns)
        // The name, two lines of the summary and the space around them.
        cellHeight: Kirigami.Units.gridUnit * 3 + Kirigami.Units.largeSpacing * 3

        delegate: AppTile {
            id: tile

            width: grid.cellWidth
            height: grid.cellHeight
            packages: page.app.packageModel
            changes: page.app.changeModel

            onClicked: {
                grid.currentIndex = tile.index;
                page.app.showApp(tile.modelData.attr, tile.modelData.id);
            }
        }

        onModelChanged: grid.currentIndex = -1
        onActiveFocusChanged: {
            if (grid.activeFocus && grid.currentIndex < 0)
                grid.currentIndex = 0;
        }
        Keys.onReturnPressed: (grid.currentItem as AppTile)?.clicked()
        Keys.onEnterPressed: (grid.currentItem as AppTile)?.clicked()

        AppsPlaceholder {
            objectName: "appsPlaceholder"
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4
            visible: grid.count === 0
            catalog: page.catalog
            packages: page.app.packageModel
        }
    }
}
