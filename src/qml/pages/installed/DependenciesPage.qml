pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

// A ScrollablePage shows only one Flickable child, and the matches keep the place in the trace.
Kirigami.Page {
    id: page

    required property var app
    readonly property bool isDependencies: true
    readonly property var dependencies: page.app.dependenciesModel

    function reset(): void {
        trace.reset();
    }

    function focusSearch(): void {
        controls.focusSearch();
    }

    title: page.dependencies.of_staged ? qsTr("Dependencies in the New System") : qsTr("Dependencies")
    padding: 0
    Kirigami.Theme.inherit: false
    Kirigami.Theme.colorSet: Kirigami.Theme.View

    actions: [
        Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: page.app.pageStack.removePage(page)
        }
    ]
    header: SearchHeader {
        clear: page.app.vibrancy

        DependencyControls {
            id: controls

            Layout.fillWidth: true
            tree: trace
        }
    }

    DependencyTree {
        id: trace

        app: page.app
        view: list

        onCleared: list.positionViewAtBeginning()
    }

    PageLoad {
        owner: page
        basis: page.dependencies.of_staged ? "staged" : ""

        onLoad: {
            if (!page.dependencies.of_staged)
                page.app.installedModel.load();
        }
    }

    Controls.ScrollView {
        anchors.fill: parent
        visible: trace.query.length === 0

        ListView {
            id: list

            objectName: "dependencyTree"
            clip: true
            model: page.dependencies
            currentIndex: -1
            activeFocusOnTab: true
            Accessible.role: Accessible.Tree
            Accessible.name: page.title

            delegate: DependencyTreeRow {
                tree: trace
            }

            ClearSelection {
                view: list
            }
        }
    }

    Controls.ScrollView {
        anchors.fill: parent
        visible: trace.query.length > 0

        ListView {
            id: matches

            objectName: "dependencyMatches"
            clip: true
            model: trace.found ? trace.found.rows : []
            currentIndex: -1
            activeFocusOnTab: true

            header: ListHeader {
                Controls.Label {
                    objectName: "dependencyMatchCount"
                    Layout.fillWidth: true
                    visible: matches.count > 0
                    padding: Kirigami.Units.largeSpacing
                    opacity: 0.75
                    text: trace.matchText
                }
            }
            delegate: DependencyMatch {
                onClicked: trace.leadTo(modelData.path)
            }

            ClearSelection {
                view: matches
            }

            Kirigami.PlaceholderMessage {
                objectName: "dependencyNoMatch"
                anchors.centerIn: parent
                width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
                visible: matches.count === 0
                text: qsTr("No matches")
                explanation: trace.down ? qsTr("Nothing below this package has such a name.") : qsTr("Nothing that needs this package has such a name.")
            }
        }
    }

    DependencyPlaceholder {
        anchors.centerIn: parent
        width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
        tree: trace
    }
}
