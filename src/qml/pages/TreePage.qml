pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/helpers.js" as Helpers
import "entries/open.js" as Entries
import "options"
import "tree"

// A ScrollablePage shows only one Flickable child and hides the rest, so each list here scrolls itself.
Kirigami.Page {
    id: page

    required property var app
    readonly property var system: page.app.systemModel
    // The options of one user, in the section of Home Manager.
    property bool home: false
    property string query: ""
    readonly property int searchLimit: 30
    readonly property var options: page.home ? page.app.homeModel : page.app.optionModel
    readonly property var treeModel: page.home ? page.app.homeTreeModel : page.app.treeModel
    readonly property bool severalUsers: page.home && page.system.home_users.length > 1
    readonly property var found: {
        if (page.query === "")
            return null;
        void page.options.revision;
        return page.options.top(page.query, page.searchLimit);
    }
    // The page of the list says why there is no Home Manager.
    readonly property bool homeless: page.home && ["none", "error"].includes(page.system.home_state)
    readonly property bool leaving: page.homeless && page.app.section === "hometree"
    readonly property bool allOpen: page.treeModel.all_open
    property int keptRow: -1
    property real keptOffset: 0

    function reset(): void {
        page.query = "";
        search.text = "";
    }

    function countFound(found: var): string {
        const matching = Helpers.matchingOptions(found.total, found.any_word);
        return found.total > found.rows.length ? qsTr("%1, the best %2 are shown").arg(matching).arg(found.rows.length) : matching;
    }

    function focusSearch(): void {
        search.forceActiveFocus();
    }

    function leave(): void {
        if (page.leaving)
            page.app.showSection("home");
    }

    function restorePlace(): void {
        if (page.keptRow < 0 || page.keptRow >= tree.count)
            return;
        tree.positionViewAtIndex(page.keptRow, ListView.Beginning);
        tree.contentY += page.keptOffset;
    }

    title: page.home ? qsTr("Home Manager") : qsTr("Options")
    padding: 0
    Kirigami.Theme.inherit: false
    Kirigami.Theme.colorSet: Kirigami.Theme.View

    // Page actions cannot show Collapse All as a toggle, so it lives in the header.
    actions: [
        ReloadAction {
            system: page.system
        }
    ]
    header: SearchHeader {
        clear: page.app.vibrancy

        OptionViews {
            objectName: "optionViews"
            Layout.fillWidth: true
            visible: !page.home
            app: page.app
            current: "tree"
        }

        HomeViews {
            Layout.fillWidth: true
            visible: page.home
            app: page.app
            current: "hometree"
        }

        DebouncedSearchField {
            id: search

            Layout.fillWidth: true
            placeholderText: !page.home ? qsTr("Search options") : page.system.home_user.length > 0 ? qsTr("Search Home Manager options of %1").arg(page.system.home_user) : qsTr("Search Home Manager options")

            onQueryCommitted: query => page.query = query
        }

        Flow {
            Layout.fillWidth: true
            visible: page.query === "" || page.severalUsers
            spacing: Kirigami.Units.smallSpacing

            HomeUserPicker {
                visible: page.severalUsers
                system: page.system
            }

            LabelButton {
                objectName: "treeFold"
                visible: page.query === ""
                text: page.allOpen ? qsTr("Collapse All") : qsTr("Expand All")
                icon.name: page.allOpen ? "go-up" : "go-down"

                onClicked: {
                    if (page.allOpen)
                        page.treeModel.collapse_all();
                    else
                        page.treeModel.expand_all();
                }
            }
        }

        OptionFilters {
            id: filters

            objectName: "treeFilters"
            Layout.fillWidth: true
            visible: page.query === ""
            options: page.treeModel

            onAreaPicked: area => {
                filters.area = area;
                page.treeModel.set_namespace(area);
            }
            onOnlyUserToggled: onlyUser => {
                filters.onlyUser = onlyUser;
                page.treeModel.set_only_user(onlyUser);
            }
            onShowTemplatedToggled: showTemplated => {
                filters.showTemplated = showTemplated;
                page.treeModel.set_show_templated(showTemplated);
            }
        }

        Controls.Label {
            objectName: "treeCount"
            Layout.fillWidth: true
            visible: page.options.size > 0
            opacity: 0.75
            font: Kirigami.Theme.smallFont
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: {
                const count = page.found ? page.countFound(page.found) : Helpers.countedOptions(page.treeModel, filters.area !== "" || filters.onlyUser || filters.showTemplated);
                return page.options.values_ready ? count : qsTr("%1 · current values are still being evaluated").arg(count);
            }
        }
    }

    // The section can still be opening, and would put this page on top again.
    onLeavingChanged: Qt.callLater(page.leave)
    Component.onCompleted: page.treeModel.open_tree()

    OptionIndexMessage {
        anchors.centerIn: parent
        width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
        app: page.app
        options: page.options
    }

    LoadingMessage {
        objectName: "treeWaiting"
        anchors.centerIn: parent
        width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
        visible: page.options.size > 0 && page.query === "" && tree.count === 0 && page.system.target_error.length === 0
        busy: page.treeModel.tree_building
        icon.name: busy ? "" : "edit-none"
        text: busy ? qsTr("Building the tree…") : qsTr("No matching options")
        explanation: busy ? "" : qsTr("Try another area.")
    }

    Connections {
        function onModelAboutToBeReset(): void {
            const top = tree.itemAt(0, tree.contentY);
            page.keptRow = tree.indexAt(0, tree.contentY);
            page.keptOffset = top ? tree.contentY - top.y : 0;
        }

        // The ListView may handle the same reset after this and go back to its first row.
        function onModelReset(): void {
            Qt.callLater(page.restorePlace);
        }

        target: page.treeModel
    }

    Controls.ScrollView {
        anchors.fill: parent
        visible: page.query === "" && page.options.size > 0

        ListView {
            id: tree

            objectName: "optionTree"
            clip: true
            model: page.treeModel
            currentIndex: -1
            reuseItems: true
            activeFocusOnTab: true
            Keys.forwardTo: tree.currentItem ? [tree.currentItem] : []

            delegate: Controls.ItemDelegate {
                id: node

                required property int index
                required property string name
                required property string label
                required property bool is_option
                required property bool has_children
                required property int option_count
                required property string value
                required property string set_by
                required property string summary
                required property int depth
                required property bool open
                required property bool has_entries

                width: ListView.view.width
                highlighted: false
                Accessible.role: Accessible.TreeItem
                Accessible.name: node.label
                Controls.ToolTip.visible: node.hovered && node.summary.length > 0
                Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
                Controls.ToolTip.text: Helpers.richText(node.summary)

                background: SelectionBackground {
                    selected: node.ListView.isCurrentItem
                    hovered: node.hovered
                }
                contentItem: RowLayout {
                    spacing: Kirigami.Units.smallSpacing

                    // Bound to the depth so a reused row never keeps the width it had before.
                    Item {
                        Layout.preferredWidth: node.depth * Kirigami.Units.largeSpacing
                        Layout.fillHeight: true

                        Repeater {
                            model: node.depth

                            delegate: Rectangle {
                                required property int index

                                x: (index + 0.5) * Kirigami.Units.largeSpacing
                                width: 1
                                // Null while the row is torn down (the tree reloads).
                                height: parent ? parent.height : 0
                                color: Kirigami.Theme.disabledTextColor
                                opacity: 0.3
                            }
                        }
                    }

                    Rectangle {
                        visible: node.depth > 0
                        Layout.preferredWidth: Kirigami.Units.smallSpacing
                        Layout.preferredHeight: 1
                        color: Kirigami.Theme.disabledTextColor
                        opacity: 0.3
                    }

                    Kirigami.Icon {
                        source: node.has_children ? (node.open ? "go-down" : "go-next") : "configure"
                        Layout.preferredWidth: Kirigami.Units.iconSizes.small
                        Layout.preferredHeight: Kirigami.Units.iconSizes.small
                        opacity: node.has_children ? 0.9 : 0.5
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 0

                        NameLabel {
                            Layout.fillWidth: true
                            name: node.label
                        }

                        Controls.Label {
                            Layout.fillWidth: true
                            visible: text.length > 0
                            textFormat: Text.PlainText
                            text: node.is_option && node.summary.length > 0 ? node.summary : node.option_count === 1 ? qsTr("1 option") : qsTr("%1 options").arg(Helpers.count(node.option_count))
                            opacity: 0.75
                            font: Kirigami.Theme.smallFont
                            elide: Text.ElideRight
                            maximumLineCount: 1
                            wrapMode: Text.Wrap
                        }

                        Flow {
                            Layout.fillWidth: true
                            Layout.topMargin: Kirigami.Units.smallSpacing
                            visible: node.is_option
                            spacing: Kirigami.Units.smallSpacing

                            Tag {
                                visible: node.value.length > 0
                                text: "= " + node.value
                                tone: "info"
                            }

                            Tag {
                                visible: node.set_by === "user"
                                text: qsTr("set in your configuration")
                                tone: "positive"
                            }

                            Tag {
                                objectName: "moduleTag"
                                visible: node.set_by === "module"
                                text: qsTr("set by a module")
                            }
                        }
                    }

                    LabelButton {
                        objectName: "rowEntries"
                        visible: node.has_entries
                        text: qsTr("Edit Entries…")
                        icon.name: "document-edit"

                        onClicked: Entries.showEntries(page.app, page.options, node.name, page)
                    }

                    Kirigami.Icon {
                        visible: !node.has_children
                        source: "go-next"
                        Layout.preferredWidth: Kirigami.Units.iconSizes.small
                        Layout.preferredHeight: Kirigami.Units.iconSizes.small
                        opacity: 0.5
                    }
                }

                onClicked: {
                    tree.currentIndex = node.index;
                    if (node.has_children)
                        page.treeModel.toggle_folder(node.name);
                    else
                        page.app.showOption(node.name, page.options);
                }
                Keys.onTabPressed: event => Helpers.tabIntoOption(event, page.app.pageStack)
                Keys.onReturnPressed: node.clicked()
                Keys.onEnterPressed: node.clicked()
                Keys.onLeftPressed: event => {
                    if (node.has_children && node.open)
                        page.treeModel.toggle_folder(node.name);
                    else
                        event.accepted = false;
                }
                Keys.onRightPressed: event => {
                    if (node.has_children && !node.open)
                        page.treeModel.toggle_folder(node.name);
                    else
                        event.accepted = false;
                }
            }
        }
    }

    Controls.ScrollView {
        anchors.fill: parent
        visible: page.query !== "" && page.options.size > 0

        TreeSearchResults {
            objectName: "treeSearchResults"
            clip: true
            app: page.app
            options: page.options
            prefix: page.home ? "home-manager.users." + page.system.home_user + "." : ""
            model: page.found ? page.found.rows : []

            onEntriesRequested: name => Entries.showEntries(page.app, page.options, name, page)
        }
    }

    NoSystemMessage {
        anchors.centerIn: parent
        width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
        app: page.app
    }
}
