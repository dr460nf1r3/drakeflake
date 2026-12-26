pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami

import "../components"
import "packages"
import "../main/helpers.js" as Helpers

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var packages: page.app.packageModel
    readonly property var changes: page.app.changeModel
    property string stageError: ""
    readonly property var setList: {
        void page.packages.revision;
        return page.packages.package_sets();
    }

    function stage(attr: string, add: bool): void {
        page.stageError = page.changes.stage_package(attr, add);
    }

    function openApps(): void {
        if (!page.app.systemModel.capabilities.apps)
            return;

        Helpers.popTo(page.app.pageStack, page);
        Helpers.push(page.app.pageStack, page.app.createPage(appsPage, {}));
    }

    function focusSearch(): void {
        searchBar.focusSearch();
    }

    title: qsTr("Packages")

    actions: [
        Kirigami.Action {
            objectName: "browseApps"
            text: qsTr("Browse Apps")
            icon.name: "package"
            tooltip: qsTr("Desktop apps with icons, sorted into categories")
            visible: page.app.systemModel.capabilities.apps

            onTriggered: page.openApps()
        }
    ]
    header: PackageSearchBar {
        id: searchBar

        app: page.app
        packages: page.packages
        query: page.app.packageQuery
        onlyInstalled: page.app.packageOnlyInstalled
        setList: page.setList
        stageError: page.stageError

        onQueryEdited: text => page.app.packageQuery = text
        onOnlyInstalledToggled: checked => {
            page.app.packageOnlyInstalled = checked;
            page.packages.set_only_installed(checked);
        }
        onStageErrorDismissed: page.stageError = ""
    }

    Component {
        id: appsPage

        AppsPage {
            app: page.app
        }
    }

    ListView {
        id: list

        model: page.packages
        currentIndex: -1
        reuseItems: true

        delegate: PackageRow {
            id: row

            width: ListView.view.width
            changes: page.changes
            packageSet: page.packages.package_set

            onStageRequested: add => page.stage(row.attr, add)
            onUndoRequested: page.changes.unstage("package:" + row.attr)
            onClicked: {
                list.currentIndex = row.index;
                page.app.showPackage(row.attr);
            }
        }
        footer: ShowMoreFooter {
            shown: list.count
            source: page.packages
        }

        Keys.onReturnPressed: (list.currentItem as Controls.ItemDelegate)?.clicked()
        Keys.onEnterPressed: (list.currentItem as Controls.ItemDelegate)?.clicked()

        ClearSelection {
            view: list
            role: "attr"
        }

        NoSystemMessage {
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4
            app: page.app
        }

        PackagePlaceholder {
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4
            visible: list.count === 0 && page.app.systemModel.target_error.length === 0
            packages: page.packages
            query: page.app.packageQuery
            onlyInstalled: page.app.packageOnlyInstalled
        }
    }
}
