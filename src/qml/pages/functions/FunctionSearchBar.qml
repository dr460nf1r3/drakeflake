pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../../main/kinds.js" as Kinds
import "names.js" as Names

Controls.Control {
    id: bar

    required property var functions
    required property string query
    property bool clear: false
    readonly property var kindOptions: Names.kindOptions(bar.functions.kinds())
    readonly property bool filtered: bar.functions.namespace !== "" || bar.functions.takes !== "" || bar.functions.returns !== ""

    signal queryEdited(string text)

    function focusSearch(): void {
        field.forceActiveFocus();
    }

    function clearFilters(): void {
        bar.functions.set_namespace("");
        bar.functions.set_takes("");
        bar.functions.set_returns("");
    }

    function clearAll(): void {
        bar.clearFilters();
        field.clearSearch();
    }

    padding: Kirigami.Units.largeSpacing

    background: SearchHeaderBackground {
        clear: bar.clear
    }
    contentItem: ColumnLayout {
        spacing: Kirigami.Units.smallSpacing

        DebouncedSearchField {
            id: field

            objectName: "functionSearch"
            Layout.fillWidth: true
            placeholderText: qsTr("Search functions by name, description or type")
            text: bar.query

            onQueryEdited: query => bar.queryEdited(query)
            onQueryCommitted: query => bar.functions.search(query)
        }

        Flow {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing
            visible: bar.functions.state === Kinds.functionsReady

            FilterPicker {
                objectName: "functionNamespaceBox"
                options: [
                    {
                        value: "",
                        label: qsTr("All namespaces")
                    }
                ].concat(bar.functions.namespaces.map(namespace => ({
                            value: namespace.name,
                            label: qsTr("%1 (%2)").arg(namespace.name).arg(namespace.count)
                        })))
                currentValue: bar.functions.namespace
                purpose: qsTr("Namespace")
                filterPlaceholder: qsTr("Filter namespaces")

                onPicked: value => bar.functions.set_namespace(value)
            }

            FilterPicker {
                id: takesBox

                objectName: "functionTakesBox"
                options: bar.kindOptions
                displayText: qsTr("Takes: %1").arg(takesBox.currentLabel)
                Controls.ToolTip.visible: takesBox.hovered && !takesBox.popupOpen
                Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
                Controls.ToolTip.text: qsTr("The kind of the first argument, from the documented type")
                currentValue: bar.functions.takes

                onPicked: value => bar.functions.set_takes(value)
            }

            FilterPicker {
                id: returnsBox

                objectName: "functionReturnsBox"
                options: bar.kindOptions
                displayText: qsTr("Returns: %1").arg(returnsBox.currentLabel)
                Controls.ToolTip.visible: returnsBox.hovered && !returnsBox.popupOpen
                Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
                Controls.ToolTip.text: qsTr("The kind of the result, from the documented type")
                currentValue: bar.functions.returns

                onPicked: value => bar.functions.set_returns(value)
            }

            IconButton {
                objectName: "clearFilters"
                visible: bar.filtered
                text: qsTr("Clear Filters")
                icon.name: "edit-clear-all"

                onClicked: bar.clearFilters()
            }
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: bar.functions.browsing
            opacity: 0.75
            font: Kirigami.Theme.smallFont
            text: Helpers.matches(bar.functions.total)
        }
    }

    // A query set elsewhere must not overwrite text still waiting for the debounce.
    Connections {
        function onState_changed(): void {
            if (!field.pending && field.text !== bar.functions.query) {
                field.text = bar.functions.query;
                bar.queryEdited(field.text);
            }
        }

        target: bar.functions
    }
}
