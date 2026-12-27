pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/kinds.js" as Kinds

Item {
    id: view

    required property var catalog
    required property var packages
    required property var changes
    property string query: ""
    property string category: ""
    // `state` shares its change signal with the messages, and a new array scrolls to the top.
    readonly property bool ready: view.catalog.state === Kinds.appsReady
    readonly property var rows: {
        void view.catalog.revision;
        return view.ready ? view.catalog.search(view.query, view.category) : [];
    }
    readonly property alias flickable: grid

    signal appPicked(string attr, string id)
    signal allPackagesRequested(string query)

    PageLoad {
        owner: view

        // Apps without a package of this system are left out, so a new index changes the list.
        basis: String(view.packages.size)
        loaded: view.ready

        onLoad: view.catalog.load(Qt.locale().uiLanguages)
    }

    ColumnLayout {
        anchors.fill: parent
        visible: view.ready
        spacing: 0

        Controls.ScrollView {
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.leftMargin: Kirigami.Units.smallSpacing
            Layout.rightMargin: Kirigami.Units.smallSpacing

            GridView {
                id: grid

                readonly property int columns: Math.max(1, Math.floor(grid.width / (Kirigami.Units.gridUnit * 14)))

                function showCurrent(): void {
                    if (grid.currentIndex >= 0)
                        grid.positionViewAtIndex(grid.currentIndex, GridView.Contain);
                }

                objectName: "appGrid"
                clip: true
                model: view.rows
                currentIndex: -1
                reuseItems: true
                activeFocusOnTab: true
                // A fraction could round to one column less.
                cellWidth: Math.max(1, Math.floor(grid.width / grid.columns))
                cellHeight: Math.ceil(nameFont.height) + Math.ceil(summaryFont.height) * 3 + Kirigami.Units.smallSpacing * 4 + Kirigami.Units.largeSpacing * 2

                delegate: AppTile {
                    id: tile

                    width: GridView.view.cellWidth
                    height: GridView.view.cellHeight
                    packages: view.packages
                    changes: view.changes

                    onClicked: {
                        grid.currentIndex = tile.index;
                        view.appPicked(tile.modelData.attr, tile.modelData.id);
                    }
                }

                // The width changes when the details open.
                onWidthChanged: Qt.callLater(grid.showCurrent)
                onActiveFocusChanged: {
                    if (grid.activeFocus && grid.currentIndex < 0)
                        grid.currentIndex = 0;
                }
                Keys.onReturnPressed: (grid.currentItem as AppTile)?.clicked()
                Keys.onEnterPressed: (grid.currentItem as AppTile)?.clicked()

                ClearSelection {
                    view: grid
                }

                FontMetrics {
                    id: nameFont

                    font.bold: true
                }

                FontMetrics {
                    id: summaryFont

                    font: Kirigami.Theme.smallFont
                }
            }
        }

        AppsFooter {
            Layout.fillWidth: true
            catalog: view.catalog
        }
    }

    AppsPlaceholder {
        objectName: "appsPlaceholder"
        anchors.centerIn: parent
        width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
        visible: grid.count === 0
        catalog: view.catalog
        packages: view.packages
        query: view.query

        onAllPackagesRequested: view.allPackagesRequested(view.query)
    }
}
