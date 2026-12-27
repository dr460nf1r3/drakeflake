pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "configured"
import "../main/helpers.js" as Helpers
import "entries/open.js" as Entries

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var configured: page.app.homeModel
    readonly property var userList: page.system.home_users
    readonly property string prefix: "home-manager.users." + page.system.home_user + "."
    readonly property var changes: page.app.changeModel
    readonly property var system: page.app.systemModel
    readonly property bool filtered: page.app.homeQuery.trim().length > 0 || page.app.homeNamespace.length > 0 || page.app.homeOnlyUser
    readonly property string homeState: page.system.home_state
    readonly property var tourAnchors: ({
            search: configuredSearch
        })

    function focusSearch(): void {
        configuredSearch.forceActiveFocus();
    }

    function clearSearch(): void {
        page.app.homeNamespace = "";
        page.configured.set_namespace("");
        page.app.homeOnlyUser = false;
        page.configured.set_only_user(false);
        configuredSearch.clearSearch();
    }

    title: qsTr("Home Manager")

    actions: [
        ReloadAction {
            system: page.system
        }
    ]
    header: SearchHeader {
        visible: page.homeState === "available"
        clear: page.app.vibrancy

        ViewTabs {
            objectName: "homeViews"
            Layout.fillWidth: true
            current: "list"
            views: [
                {
                    name: "list",
                    title: qsTr("List"),
                    icon: "view-list-details"
                },
                {
                    name: "tree",
                    title: qsTr("Tree"),
                    icon: "view-list-tree"
                }
            ]

            onPicked: name => {
                if (name !== "tree")
                    return;

                page.app.showSection("tree");
                page.app.sectionPages.tree.showScope("home");
            }
        }

        DebouncedSearchField {
            id: configuredSearch

            Layout.fillWidth: true
            placeholderText: page.system.home_user.length > 0 ? qsTr("Search Home Manager options of %1").arg(page.system.home_user) : qsTr("Search Home Manager options")
            text: page.app.homeQuery

            onQueryEdited: query => page.app.homeQuery = query
            onQueryCommitted: query => page.configured.search(query)
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            FilterPicker {
                objectName: "userPicker"
                visible: page.userList.length > 1
                options: page.userList.map(name => ({
                            value: name,
                            label: name
                        }))
                currentValue: page.system.home_user
                purpose: qsTr("User")
                filterPlaceholder: qsTr("Filter users")

                onPicked: value => page.system.select_home_user(value)
            }

            OptionFilters {
                Layout.fillWidth: true
                options: page.configured
                area: page.app.homeNamespace
                onlyUser: page.app.homeOnlyUser
                showTemplated: page.app.homeShowTemplated

                onAreaPicked: area => {
                    page.app.homeNamespace = area;
                    page.configured.set_namespace(area);
                }
                onOnlyUserToggled: onlyUser => {
                    page.app.homeOnlyUser = onlyUser;
                    page.configured.set_only_user(onlyUser);
                }
                onShowTemplatedToggled: showTemplated => {
                    page.app.homeShowTemplated = showTemplated;
                    page.configured.set_show_templated(showTemplated);
                }
            }
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: page.configured.values_ready
            opacity: 0.75
            font: Kirigami.Theme.smallFont
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: Helpers.countedOptions(page.configured, page.filtered || page.app.homeShowTemplated)
        }
    }

    ListView {
        id: list

        model: page.configured
        currentIndex: -1
        reuseItems: true

        delegate: ConfiguredRow {
            id: row

            required property string kind
            required property string type_name

            described: true
            typeText: Helpers.typeText(row.type_name, row.kind)
            changes: page.changes
            prefix: page.prefix

            onOpened: name => {
                list.currentIndex = row.index;
                page.app.showOption(name, page.configured);
            }
            onEntriesRequested: name => Entries.showEntries(page.app, page.configured, name, page)
        }
        header: RelatedHits {
            width: list.width
            app: page.app
            options: page.configured
            query: page.app.homeQuery
        }
        footer: ShowMoreFooter {
            shown: list.count
            source: page.configured
        }

        Keys.onTabPressed: event => Helpers.tabIntoOption(event, page.app.pageStack)
        Keys.onReturnPressed: (list.currentItem as Controls.ItemDelegate)?.clicked()
        Keys.onEnterPressed: (list.currentItem as Controls.ItemDelegate)?.clicked()

        ClearSelection {
            view: list
            role: "name"
        }

        NoSystemMessage {
            anchors.centerIn: parent
            width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
            app: page.app
        }

        LoadingMessage {
            id: placeholder

            readonly property string problem: page.configured.error || page.configured.values_error
            readonly property bool ownHome: page.homeState === "none" && page.system.capabilities.whole_system === false
            readonly property bool failed: page.homeState === "error" || placeholder.problem.length > 0

            objectName: "homePlaceholder"
            anchors.centerIn: parent
            width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
            visible: list.count === 0 && page.system.target_error.length === 0
            busy: page.homeState === "unknown" || page.homeState !== "none" && !placeholder.failed && !page.configured.values_ready
            icon.name: placeholder.busy ? "" : page.homeState === "none" ? "user" : placeholder.failed ? "data-error" : "view-list-details"
            text: {
                if (page.homeState === "unknown")
                    return qsTr("Checking for Home Manager…");
                if (placeholder.ownHome)
                    return qsTr("This target is a home of its own");
                if (page.homeState === "none")
                    return qsTr("Home Manager is not set up on this host");
                if (page.homeState === "error")
                    return qsTr("Could not check for Home Manager");
                if (placeholder.problem.length > 0)
                    return qsTr("Could not evaluate your configuration");
                if (!page.configured.values_ready)
                    return qsTr("Reading Home Manager options…");
                return qsTr("No matching options");
            }
            explanation: {
                if (page.homeState === "unknown")
                    return qsTr("The host's configuration is being read.");
                if (placeholder.ownHome)
                    return qsTr("Its settings are ordinary options.");
                if (page.homeState === "none")
                    return qsTr("Import Home Manager as a system module in your flake (home-manager.nixosModules.home-manager, or darwinModules on a Mac) and set up a user under home-manager.users. Their settings then show here.");
                if (page.homeState === "error")
                    return Helpers.richText(page.system.home_error);
                if (placeholder.problem.length > 0)
                    return Helpers.richText(placeholder.problem);
                if (!page.configured.values_ready)
                    return Helpers.richText(qsTr("Home Manager options and values of %1 are being evaluated.").arg(page.system.home_user));
                return qsTr("Try fewer or different words, or another area.");
            }

            helpfulAction: Kirigami.Action {
                enabled: placeholder.ownHome || page.homeState === "available" && page.configured.values_ready && !placeholder.failed
                text: placeholder.ownHome ? qsTr("Show Options") : qsTr("Clear Search and Filters")
                icon.name: placeholder.ownHome ? "configure" : "edit-clear"

                onTriggered: placeholder.ownHome ? page.app.showSection("options") : page.clearSearch()
            }
        }
    }
}
