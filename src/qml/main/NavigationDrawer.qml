pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "drawer.js" as Drawer
import "helpers.js" as Helpers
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
    required property var targets
    required property var system
    readonly property bool wholeSystem: drawer.system?.capabilities.whole_system !== false
    readonly property Flickable scroller: ((drawer.contentItem as Kirigami.HeaderFooterLayout)?.contentItem as Controls.ScrollView)?.contentItem as Flickable
    property real settledY: 0
    property real settledHeight: 0
    property bool switching: false
    // The entry that shows no tooltip until the pointer leaves it.
    property Controls.ItemDelegate hushed: null
    property var hushedTip: null
    property Item fade: null

    signal sectionChosen(string name)
    signal targetsRequested
    signal targetChosen(string name)

    function openTargets(): void {
        (targetLoader.item as TargetButton)?.open();
    }

    function leaf(section: string): var {
        return Array.from(drawer.actions).find(action => action.section === section) ?? null;
    }

    // The tooltip of a clicked entry would cover the page that the click opened.
    function hush(action: var): void {
        const entry = Drawer.rowOf(drawer.scroller.contentItem, action)?.children[0] as Controls.ItemDelegate;

        if (!entry?.hovered)
            return;

        drawer.hushed = entry;
        drawer.hushedTip = Array.from(entry.data).find(child => child instanceof Controls.ToolTip) ?? null;
    }

    // Kirigami keeps room for the icon of a heading, also when it has none.
    function alignHeadings(): void {
        for (const action of drawer.actions) {
            if (!action.expandible)
                continue;
            const [entry, heading] = Drawer.rowOf(drawer.scroller.contentItem, action).children;
            for (const icon of Drawer.iconsIn(heading)) {
                icon.visible = false;
                icon.parent.parent.leftPadding = entry.leftPadding;
            }
        }
    }

    // Kirigami scrolls by one row for a newly checked entry, although it is in view and past the end of the list.
    function holdPosition(): void {
        if (drawer.scroller === null)
            return;

        drawer.switching = true;
        drawer.scroller.contentY = drawer.settledY;
        Qt.callLater(drawer.restorePosition);
    }

    function rememberPosition(): void {
        if (!drawer.switching)
            drawer.settledY = drawer.scroller.contentY;
    }

    // A question above the window makes the list lower.
    function followHeight(): void {
        const row = Drawer.rowOf(drawer.scroller.contentItem, drawer.leaf(Sections.sidebarEntry(drawer.section)));
        const top = row?.mapToItem(drawer.scroller.contentItem, 0, 0).y ?? 0;
        const seen = row !== null && (drawer.settledHeight === 0 || top >= drawer.settledY && top + row.height <= drawer.settledY + drawer.settledHeight);

        drawer.settledHeight = drawer.scroller.height;

        if (seen)
            drawer.restorePosition();
    }

    // Breeze marks an entry that gets the focus back from a dialog, next to the current one.
    function moveFocus(row: Item): void {
        const entry = row?.children[0] as Controls.ItemDelegate;
        const focused = drawer.scroller.Window.activeFocusItem as Controls.ItemDelegate;

        if (entry && focused && focused !== entry && Drawer.actionOf(focused) !== undefined)
            entry.forceActiveFocus(Qt.MouseFocusReason);
    }

    function restorePosition(): void {
        const switched = drawer.switching;
        drawer.switching = false;

        // Before the first layout nothing is out of view.
        if (drawer.scroller.height === 0)
            return;

        const row = Drawer.rowOf(drawer.scroller.contentItem, drawer.leaf(Sections.sidebarEntry(drawer.section)));
        const top = row === null ? drawer.settledY : row.mapToItem(drawer.scroller.contentItem, 0, 0).y;
        const needed = row === null ? 0 : top + row.height - drawer.scroller.height;

        // An entry that was clicked under the fade stays under the pointer.
        const clicked = (row?.children[0] as Controls.ItemDelegate)?.hovered === true;
        const bottom = clicked ? needed : Math.min(Math.max(0, drawer.scroller.contentHeight - drawer.scroller.height), needed + drawer.fade.height);

        drawer.moveFocus(switched ? row : null);
        drawer.scroller.contentY = Math.min(top, Math.max(bottom, drawer.settledY));
        drawer.settledY = drawer.scroller.contentY;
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
        readonly property real headerIconSize: drawer.macos ? drawerHeader.largestIcon : Math.min(drawerHeader.largestIcon, drawer.toolBarHeight - drawerHeader.topPadding - drawerHeader.bottomPadding)

        preferredHeight: drawer.macos ? Math.max(drawer.toolBarHeight, drawerHeader.headerIconSize + Kirigami.Units.smallSpacing * 2) : drawer.toolBarHeight
        topPadding: drawerHeader.bottomPadding
        separatorVisible: !drawer.macos

        contentItem: RowLayout {
            id: headerRow

            anchors.fill: parent
            anchors.leftMargin: drawer.macos ? Kirigami.Units.largeSpacing : drawerHeader.entry.leftPadding - drawerHeader.iconOffset - drawerHeader.leftPadding
            spacing: drawer.macos ? Kirigami.Units.smallSpacing : Kirigami.Units.largeSpacing - drawerHeader.iconOffset

            Logo {
                objectName: "drawerLogo"
                Layout.preferredWidth: drawerHeader.headerIconSize
                Layout.preferredHeight: drawerHeader.headerIconSize
                Controls.ToolTip.visible: logoPointer.hovered
                Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
                Controls.ToolTip.text: Helpers.richText(qsTr("Target: %1 (%2)").arg((targetLoader.item as TargetButton)?.shownName ?? "").arg(Helpers.targetPickerShortcut()))

                // A collapsed header has no room for the target button.
                TapHandler {
                    enabled: drawer.collapsed

                    onTapped: drawer.openTargets()
                }

                HoverHandler {
                    id: logoPointer

                    enabled: drawer.collapsed
                    cursorShape: Qt.PointingHandCursor
                }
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

            Loader {
                id: targetLoader

                active: drawer.targets !== null
                visible: targetLoader.active
                // A collapsed header only has room for the logo. The menu still opens there for the shortcut.
                Layout.preferredWidth: drawer.collapsed ? 0 : targetLoader.implicitWidth
                Layout.rightMargin: drawer.collapsed ? 0 : Kirigami.Units.smallSpacing
                Layout.fillHeight: true
                // Beyond the row the header cuts off the frame.
                Layout.maximumHeight: Math.min(targetLoader.implicitHeight, headerRow.height)
                opacity: drawer.collapsed ? 0 : 1

                sourceComponent: TargetButton {
                    targets: drawer.targets
                    system: drawer.system
                    shortcuts: true
                    display: Controls.AbstractButton.IconOnly
                    activeFocusOnTab: !drawer.collapsed

                    onChosen: name => drawer.targetChosen(name)
                    onManageRequested: drawer.targetsRequested()
                }
            }
        }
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
        Qt.callLater(drawer.alignHeadings);
        Qt.callLater(() => changeBadge.createObject(Drawer.rowOf(drawer.scroller.contentItem, drawer.leaf("changes")).children.find(item => item.checked !== undefined)));
        drawer.fade = moreBelow.createObject(drawer.scroller.parent, {
            list: drawer.scroller
        });

        if (drawer.macos)
            // A visual parent: the drawer itself is a popup, not an item.
            drawer.background = plainBackground.createObject(drawer.contentItem);
    }

    Connections {
        function onContentYChanged(): void {
            // Undone at once, because a later correction shows for one frame.
            if (drawer.switching)
                drawer.scroller.contentY = drawer.settledY;
            else
                Qt.callLater(drawer.rememberPosition);
        }

        function onHeightChanged(): void {
            Qt.callLater(drawer.followHeight);
        }

        target: drawer.scroller
    }

    Connections {
        function onHoveredChanged(): void {
            drawer.hushedTip = null;
            drawer.hushed = null;
        }

        target: drawer.hushed
    }

    Binding {
        when: drawer.hushedTip !== null
        target: drawer.hushedTip
        property: "visible"
        value: false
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
            visible: Sections.sidebar({
                macos: drawer.macos,
                wholeSystem: drawer.wholeSystem,
                generations: drawer.generations,
                hive: drawer.hive
            }).some(entry => entry.name === leafAction.section)
            checkable: true
            checked: leafAction.current
            tooltip: leafAction.fleetCounted ? Helpers.nodesToCheck(drawer.fleetCount) : leafAction.entry.tooltip

            onCheckedChanged: drawer.holdPosition()
            onTriggered: {
                drawer.hush(leafAction);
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

    // Collapsed, the entry shows only its icon.
    Component {
        id: changeBadge

        Rectangle {
            objectName: "changeBadge"
            anchors.right: parent?.right
            anchors.top: parent?.top
            anchors.margins: Kirigami.Units.smallSpacing / 2
            z: 1
            visible: drawer.collapsed && drawer.changeCount > 0
            width: Math.max(height, badgeText.implicitWidth + Kirigami.Units.smallSpacing * 2)
            height: badgeText.implicitHeight
            radius: height / 2
            color: Kirigami.Theme.highlightColor

            Controls.Label {
                id: badgeText

                anchors.centerIn: parent
                font: Kirigami.Theme.smallFont
                color: Kirigami.Theme.highlightedTextColor
                text: drawer.changeCount
                Accessible.ignored: true
            }
        }
    }

    Component {
        id: moreBelow

        MoreBelow {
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
