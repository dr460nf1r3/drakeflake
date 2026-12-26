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
    readonly property alias flickable: list

    signal appPicked(string attr, string id)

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

            ListView {
                id: list

                objectName: "appList"
                clip: true
                model: view.rows
                currentIndex: -1
                reuseItems: true
                activeFocusOnTab: true

                delegate: AppTile {
                    id: tile

                    width: ListView.view.width
                    packages: view.packages
                    changes: view.changes

                    onClicked: {
                        list.currentIndex = tile.index;
                        view.appPicked(tile.modelData.attr, tile.modelData.id);
                    }
                }

                onActiveFocusChanged: {
                    if (list.activeFocus && list.currentIndex < 0)
                        list.currentIndex = 0;
                }
                Keys.onReturnPressed: (list.currentItem as AppTile)?.clicked()
                Keys.onEnterPressed: (list.currentItem as AppTile)?.clicked()

                ClearSelection {
                    view: list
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
        width: parent.width - Kirigami.Units.gridUnit * 4
        visible: list.count === 0
        catalog: view.catalog
        packages: view.packages
    }
}
