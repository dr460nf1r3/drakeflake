pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

ColumnLayout {
    id: controls

    required property DependencyTree tree
    readonly property var dependencies: controls.tree.dependencies

    function focusSearch(): void {
        search.forceActiveFocus();
    }

    spacing: Kirigami.Units.smallSpacing

    Connections {
        function onCleared(): void {
            search.text = "";
        }

        target: controls.tree
    }

    DebouncedSearchField {
        id: search

        objectName: "dependencySearch"
        Layout.fillWidth: true
        placeholderText: qsTr("Search in this tree")

        onQueryCommitted: query => controls.tree.query = query.trim()
    }

    Flow {
        Layout.fillWidth: true
        spacing: Kirigami.Units.largeSpacing

        FilterPicker {
            id: direction

            objectName: "dependencyDirection"
            currentValue: controls.tree.down ? "needs" : "users"
            options: [
                {
                    label: qsTr("Needed by"),
                    value: "users"
                },
                {
                    label: qsTr("Needs"),
                    value: "needs"
                }
            ]
            purpose: qsTr("Direction")

            onPicked: value => {
                controls.dependencies.show_way(value);
                controls.tree.reset();
            }
        }

        Controls.CheckBox {
            objectName: "dependencyKept"
            height: direction.height
            visible: controls.tree.down
            text: qsTr("Only what nothing else needs")
            checked: controls.dependencies.way === "kept"

            onToggled: {
                controls.dependencies.show_way(checked ? "kept" : "needs");
                controls.tree.reset();
            }
        }
    }

    Controls.Label {
        objectName: "dependencyNote"
        Layout.fillWidth: true
        visible: controls.dependencies.status === "ready"
        opacity: 0.75
        font: Kirigami.Theme.smallFont
        wrapMode: Text.Wrap
        text: {
            switch (controls.dependencies.way) {
            case "users":
                return qsTr("Each row needs the row above it: one of its files holds the path. That says that it can use it, not that it does.");
            case "needs":
                return qsTr("Each row is needed by the row above it. The sizes do not add up, because other packages can need the same row.");
            default:
                return qsTr("Each row goes away with the row above it. Together with the package itself, the rows add up to what it frees.");
            }
        }
    }

    RowLayout {
        Layout.fillWidth: true
        visible: controls.dependencies.target.length > 0
        spacing: Kirigami.Units.largeSpacing

        Controls.Label {
            objectName: "dependencyTarget"
            Layout.fillWidth: true
            Layout.maximumWidth: Math.ceil(implicitWidth)
            textFormat: Text.PlainText
            elide: Text.ElideRight
            text: Helpers.fill(qsTr("Only the ways to %1"), controls.dependencies.target)
        }

        LabelButton {
            objectName: "dependencyShowAll"
            text: qsTr("Show All")
            icon.name: "edit-clear"

            onClicked: controls.dependencies.show_all()
        }

        Item {
            Layout.fillWidth: true
        }
    }

    ErrorMessage {
        objectName: "dependencyError"
        Layout.fillWidth: true
        problem: controls.tree.error
    }
}
