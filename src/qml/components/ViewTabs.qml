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
    readonly property var shownViews: tabs.views.filter(view => !tabs.hidden.includes(view.name))
    // Measured from the titles, since the look of a button depends on this and its width on its look.
    readonly property list<real> titleWidths: tabs.shownViews.map(view => metrics.advanceWidth(view.title))
    readonly property real besideTitle: Kirigami.Units.gridUnit * 3.5
    // Equal shares cut a long title in a narrow window.
    readonly property bool equal: tabs.width >= tabs.shownViews.length * (Math.max(...tabs.titleWidths) + tabs.besideTitle)
    // The settings need the room in the smallest window. Dropping icons at width 0 is a binding loop in the first layout.
    readonly property bool icons: tabs.width === 0 || tabs.width >= tabs.titleWidths.reduce((sum, width) => sum + width + tabs.besideTitle, 0)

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
            Layout.preferredWidth: tabs.equal ? 1 : metrics.advanceWidth(tab.modelData.title) + tabs.besideTitle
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
