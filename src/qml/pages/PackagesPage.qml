pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/kinds.js" as Kinds
import "packages"

// A ScrollablePage shows only one Flickable child and hides the rest, so each list here scrolls itself.
Kirigami.Page {
    id: page

    required property var app
    readonly property var packages: page.app.packageModel
    readonly property var changes: page.app.changeModel
    readonly property bool hasApps: page.app.systemModel.capabilities.apps === true
    // Until the user picks a view, the apps come first only when their list is on this computer.
    readonly property string view: page.app.packageView || ([Kinds.appsAbsent, Kinds.appsFailed].includes(page.app.catalogModel.state) ? "packages" : "apps")
    readonly property bool showsApps: page.hasApps && page.view === "apps"
    readonly property bool hasSystem: page.app.systemModel.target_error.length === 0
    property string stageError: ""
    readonly property var setList: {
        void page.packages.revision;
        return page.packages.package_sets();
    }

    function stage(attr: string, add: bool): void {
        page.stageError = page.changes.stage_package(attr, add);
    }

    function focusSearch(): void {
        if (page.showsApps)
            appBar.focusSearch();
        else
            searchBar.focusSearch();
    }

    title: qsTr("Packages")
    padding: 0
    Kirigami.Theme.inherit: false
    Kirigami.Theme.colorSet: Kirigami.Theme.View

    actions: ReloadAction {
        system: page.app.systemModel
        tooltip: qsTr("Read the packages of your flake again")
    }
    header: SearchHeader {
        clear: page.app.vibrancy

        ViewTabs {
            objectName: "packageViews"
            Layout.fillWidth: true
            visible: page.hasApps
            current: page.view
            views: [
                {
                    name: "apps",
                    title: qsTr("Apps"),
                    icon: "view-list-icons"
                },
                {
                    name: "packages",
                    title: qsTr("All Packages"),
                    icon: "package"
                }
            ]

            onPicked: name => page.app.packageView = name
        }

        AppSearchBar {
            id: appBar

            Layout.fillWidth: true

            // Without a list the page itself shows the error.
            visible: page.showsApps && page.hasSystem && appsView.ready
            apps: appsView
        }

        PackageSearchBar {
            id: searchBar

            Layout.fillWidth: true
            visible: !page.showsApps
            packages: page.packages
            query: page.app.packageQuery
            onlyInstalled: page.app.packageOnlyInstalled
            setList: page.setList
            stageError: page.stageError
            // Without rows the page itself shows the error.
            listed: list.count > 0

            onQueryEdited: text => page.app.packageQuery = text
            onOnlyInstalledToggled: checked => {
                page.app.packageOnlyInstalled = checked;
                page.packages.set_only_installed(checked);
            }
            onStageErrorDismissed: page.stageError = ""
        }

        PolicyNotice {
            Layout.fillWidth: true
            packages: page.packages
            changes: page.changes
        }
    }

    AppsView {
        id: appsView

        objectName: "appsView"
        anchors.fill: parent
        visible: page.showsApps && page.hasSystem
        catalog: page.app.catalogModel
        packages: page.packages
        changes: page.changes

        onAppPicked: (attr, id) => page.app.showApp(attr, id)
        onAllPackagesRequested: query => {
            page.app.packageView = "packages";
            page.app.packageQuery = query;
            page.app.packageOnlyInstalled = false;
            page.packages.set_only_installed(false);
            page.packages.set_package_set("");
            page.packages.set_command_mode(false);
            page.packages.search(query);
        }
    }

    Controls.ScrollView {
        anchors.fill: parent
        visible: !page.showsApps

        ListView {
            id: list

            objectName: "packageList"
            clip: true
            model: page.packages
            currentIndex: -1
            reuseItems: true
            activeFocusOnTab: true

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
        }
    }

    PackagePlaceholder {
        objectName: "packagePlaceholder"
        anchors.centerIn: parent
        width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
        visible: !page.showsApps && list.count === 0 && page.hasSystem
        packages: page.packages
        query: page.app.packageQuery
        onlyInstalled: page.app.packageOnlyInstalled
    }

    NoSystemMessage {
        anchors.centerIn: parent
        width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
        app: page.app
    }
}
