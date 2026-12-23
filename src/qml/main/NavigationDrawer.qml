pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "sections.js" as Sections

Kirigami.GlobalDrawer {
    id: drawer

    required property string section
    required property real windowWidth
    required property bool generations
    required property bool hive
    required property int fleetCount
    required property int pullsCount
    required property int changeCount
    required property bool running
    required property bool macos
    required property real toolBarHeight
    required property bool vibrancy
    readonly property Flickable scroller: ((drawer.contentItem as Kirigami.HeaderFooterLayout)?.contentItem as Controls.ScrollView)?.contentItem as Flickable
    property real settledY: 0
    property bool switching: false

    signal sectionChosen(string name)

    function leaf(section: string): var {
        for (const action of drawer.actions) {
            if (action.section === section)
                return action;
        }

        return null;
    }

    function rowOf(item: Item, action: var): Item {
        // qmllint disable missing-property
        if (item["tAction"] === action)
            // qmllint enable missing-property
            return item;

        for (const child of item.children) {
            const found = drawer.rowOf(child, action);
            if (found !== null)
                return found;
        }

        return null;
    }

    function rememberPosition(): void {
        if (!drawer.switching)
            drawer.settledY = drawer.scroller.contentY;
    }

    function restorePosition(): void {
        const row = drawer.rowOf(drawer.scroller.contentItem, drawer.leaf(Sections.sidebarEntry(drawer.section)));
        const top = row === null ? drawer.settledY : row.mapToItem(drawer.scroller.contentItem, 0, 0).y;
        const bottom = row === null ? 0 : top + row.height - drawer.scroller.height;

        drawer.scroller.contentY = Math.min(top, Math.max(bottom, drawer.settledY));
        drawer.settledY = drawer.scroller.contentY;
        drawer.switching = false;
    }

    isMenu: false
    modal: false
    // Collapses to icons by the window width, since wideScreen depends on the drawer's own width.
    collapsed: drawer.windowWidth < Kirigami.Units.gridUnit * 45
    preferredSize: Kirigami.Units.gridUnit * 13
    collapsible: true
    showHeaderWhenCollapsed: true

    header: Kirigami.AbstractApplicationHeader {
        id: drawerHeader

        readonly property Controls.ItemDelegate entry: Controls.ItemDelegate {
        }
        readonly property real iconOffset: (Kirigami.Units.iconSizes.medium - Kirigami.Units.iconSizes.smallMedium) / 2
        readonly property real largestIcon: drawer.collapsed ? Kirigami.Units.iconSizes.medium : Kirigami.Units.iconSizes.large
        // The logo shrinks to fit, so the header ends where the page toolbar ends.
        readonly property real headerIconSize: drawer.macos ? drawerHeader.largestIcon : Math.min(drawerHeader.largestIcon, drawer.toolBarHeight - Kirigami.Units.smallSpacing * 2)

        preferredHeight: drawer.macos ? Math.max(drawer.toolBarHeight, drawerHeader.headerIconSize + Kirigami.Units.smallSpacing * 2) : drawer.toolBarHeight
        topPadding: drawerHeader.bottomPadding
        separatorVisible: !drawer.macos

        contentItem: RowLayout {
            anchors.fill: parent
            anchors.leftMargin: drawer.macos ? Kirigami.Units.largeSpacing : drawerHeader.entry.leftPadding - drawerHeader.iconOffset - drawerHeader.leftPadding
            spacing: drawer.macos ? Kirigami.Units.smallSpacing : Kirigami.Units.largeSpacing - drawerHeader.iconOffset

            Logo {
                objectName: "drawerLogo"
                Layout.preferredWidth: drawerHeader.headerIconSize
                Layout.preferredHeight: drawerHeader.headerIconSize
            }

            Kirigami.Heading {
                id: drawerTitle

                level: 2
                text: qsTr("DrakeFlake")
                visible: !drawer.collapsed
                wrapMode: Text.NoWrap
                Layout.fillWidth: true
                Layout.minimumWidth: drawerTitle.implicitWidth
            }
        }
    }

    // Kirigami scrolls by one row for a newly checked entry, although it is in view and past the end of the list.
    onSectionChanged: {
        drawer.switching = true;
        Qt.callLater(drawer.restorePosition);
    }
    Component.onCompleted: {
        const built = [];
        let group = -1;

        for (const entry of Sections.all()) {
            if (entry.viewOf !== undefined)
                continue;
            if (group >= 0 && entry.group !== group) {
                built.push(separatorAction.createObject(drawer));
                built.push(headingAction.createObject(drawer, {
                    text: Sections.groups()[entry.group]
                }));
            }
            group = entry.group;
            built.push(sectionAction.createObject(drawer, {
                entry: entry
            }));
        }
        drawer.actions = built;

        if (drawer.macos)
            // A visual parent: the drawer itself is a popup, not an item.
            drawer.background = plainBackground.createObject(drawer.contentItem);
    }

    Connections {
        function onContentYChanged(): void {
            Qt.callLater(drawer.rememberPosition);
        }

        target: drawer.scroller
    }

    Component {
        id: sectionAction

        Kirigami.Action {
            id: leafAction

            required property var entry
            readonly property string section: leafAction.entry.name
            readonly property bool current: Sections.sidebarEntry(drawer.section) === leafAction.section
            readonly property bool counted: leafAction.section === "changes" && drawer.changeCount > 0
            readonly property bool pullsCounted: leafAction.section === "pulls" && drawer.pullsCount > 0
            readonly property bool fleetCounted: leafAction.section === "fleet" && drawer.fleetCount > 0

            text: {
                if (leafAction.counted)
                    return qsTr("Changes (%1)").arg(drawer.changeCount);
                if (leafAction.pullsCounted)
                    return qsTr("Pull Requests (%1)").arg(drawer.pullsCount);
                if (leafAction.fleetCounted)
                    return qsTr("Fleet (%1)").arg(drawer.fleetCount);
                return leafAction.section === "log" && drawer.running ? qsTr("Console (running)") : leafAction.entry.title;
            }
            icon.name: leafAction.entry.icon
            visible: Sections.offered(leafAction.section, drawer.macos) && (leafAction.entry.needsGenerations !== true || drawer.generations) && (leafAction.entry.needsHive !== true || drawer.hive)
            checkable: true
            checked: leafAction.current
            tooltip: leafAction.entry.tooltip

            onTriggered: {
                drawer.sectionChosen(leafAction.section);

                // A click toggles the mark, also on the entry that is already open.
                leafAction.checked = Qt.binding(() => leafAction.current);
            }
        }
    }

    Component {
        id: separatorAction

        Kirigami.Action {
            separator: true
            visible: drawer.collapsed
        }
    }

    Component {
        id: headingAction

        // Kirigami draws an expandible action as a heading only when it has children.
        Kirigami.Action {
            expandible: true
            visible: !drawer.collapsed

            Kirigami.Action {
                visible: false
            }
        }
    }

    Component {
        id: plainBackground

        Rectangle {
            color: drawer.vibrancy ? "transparent" : Kirigami.Theme.backgroundColor
        }
    }

    Binding {
        when: drawer.vibrancy
        target: drawerHeader.background
        property: "color"
        value: "transparent"
    }
}
