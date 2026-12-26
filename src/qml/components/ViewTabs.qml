pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

RowLayout {
    id: tabs

    // Each view has a `name`, a `title` and an `icon`.
    required property var views
    required property string current
    // Breeze reads the parent of a button that a changed list destroys, so a view is hidden and not left out.
    property list<string> hidden: []
    readonly property var shownTabs: tabs.visibleChildren.filter(child => child.modelData !== undefined)
    readonly property real widestTab: Math.max(0, ...tabs.shownTabs.map(child => child.implicitWidth))
    // Equal shares cut a long title in a narrow window.
    readonly property bool equal: tabs.width >= tabs.shownTabs.length * (tabs.widestTab + tabs.spacing)
    readonly property real titlesWidth: tabs.views.filter(view => !tabs.hidden.includes(view.name)).reduce((sum, view) => sum + metrics.advanceWidth(view.title), 0)
    // Without icons the titles of the settings fit the smallest window.
    readonly property bool icons: tabs.width >= tabs.titlesWidth + tabs.shownTabs.length * Kirigami.Units.gridUnit * 3.5

    signal picked(string name)

    spacing: Kirigami.Units.smallSpacing

    FontMetrics {
        id: metrics
    }

    Repeater {
        model: tabs.views

        delegate: Controls.Button {
            id: tab

            required property var modelData

            visible: !tabs.hidden.includes(tab.modelData.name)
            Layout.fillWidth: true
            Layout.preferredWidth: tabs.equal ? 1 : tab.implicitWidth
            text: tab.modelData.title
            icon.name: tab.modelData.icon
            display: tabs.icons ? Controls.AbstractButton.TextBesideIcon : Controls.AbstractButton.TextOnly
            highlighted: tab.modelData.name === tabs.current
            Accessible.role: Accessible.PageTab
            Accessible.selected: tab.highlighted

            Binding on leftPadding {
                when: !tabs.icons
                value: Kirigami.Units.largeSpacing
            }
            Binding on rightPadding {
                when: !tabs.icons
                value: Kirigami.Units.largeSpacing
            }

            onClicked: tabs.picked(tab.modelData.name)
        }
    }
}
