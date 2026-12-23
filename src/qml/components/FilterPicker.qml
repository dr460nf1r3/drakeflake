pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

// Button opening a filterable list because ComboBox popups scroll badly and paint outside themselves.
Controls.Button {
    id: picker

    property var options: []
    property string currentValue: ""
    // What the choice is for. The button text alone names only the value.
    property string purpose: ""
    property string filterPlaceholder: qsTr("Filter")
    readonly property string currentLabel: {
        const found = picker.options.find(option => option.value === picker.currentValue);
        return found ? found.label : "";
    }
    property alias filterText: filter.text
    readonly property bool popupOpen: popup.opened

    signal picked(string value)

    function open(): void {
        popup.open();
    }

    function close(): void {
        popup.close();
    }

    function move(step: int): void {
        list.currentIndex = Math.max(0, Math.min(list.count - 1, list.currentIndex + step));
    }

    function choose(value: string): void {
        popup.close();

        if (value !== picker.currentValue)
            picker.picked(value);
    }

    text: picker.currentLabel
    Accessible.name: picker.purpose.length > 0 ? qsTr("%1: %2").arg(picker.purpose).arg(picker.currentLabel) : picker.currentLabel
    LayoutMirroring.enabled: true
    LayoutMirroring.childrenInherit: false

    onClicked: popup.open()

    icon {
        name: "arrow-down"
        width: Kirigami.Units.iconSizes.sizeForLabels
        height: Kirigami.Units.iconSizes.sizeForLabels
    }

    Controls.Popup {
        id: popup

        objectName: "popup"
        popupType: Controls.Popup.Item
        y: picker.height
        width: Math.max(picker.width, Kirigami.Units.gridUnit * 18)
        height: Math.min(Kirigami.Units.gridUnit * 24, popup.implicitHeight)
        margins: Kirigami.Units.smallSpacing
        padding: Kirigami.Units.smallSpacing
        focus: true

        // The application palette stays light where the theme is dark, so the surface is set here.
        background: Rectangle {
            color: Kirigami.Theme.backgroundColor
            radius: Kirigami.Units.cornerRadius
            border.width: 1
            border.color: Qt.alpha(Kirigami.Theme.textColor, 0.25)
        }
        contentItem: ColumnLayout {
            spacing: Kirigami.Units.smallSpacing

            Kirigami.SearchField {
                id: filter

                focusSequences: []
                objectName: "filter"
                Layout.fillWidth: true
                placeholderText: picker.filterPlaceholder
                // Only Enter picks: auto-accept would pick while typing.
                autoAccept: false

                onAccepted: {
                    if (list.count > 0)
                        picker.choose(list.model[list.currentIndex].value);
                }
                Keys.onDownPressed: picker.move(1)
                Keys.onUpPressed: picker.move(-1)

                FieldMenu {
                    target: filter
                }
            }

            ListView {
                id: list

                objectName: "list"
                Layout.fillWidth: true
                Layout.fillHeight: true
                implicitHeight: list.count === 0 ? emptyHint.implicitHeight : list.contentHeight
                clip: true
                model: {
                    const needle = filter.text.trim().toLowerCase();
                    return needle.length === 0 ? picker.options : picker.options.filter(option => option.label.toLowerCase().indexOf(needle) >= 0);
                }

                Controls.ScrollBar.vertical: Controls.ScrollBar {
                }
                delegate: Controls.ItemDelegate {
                    id: choice

                    required property var modelData

                    objectName: "choice"
                    width: ListView.view.width
                    text: choice.modelData.label
                    highlighted: choice.ListView.isCurrentItem
                    font.bold: choice.modelData.value === picker.currentValue

                    onClicked: picker.choose(choice.modelData.value)
                }

                onModelChanged: list.currentIndex = 0

                Kirigami.PlaceholderMessage {
                    id: emptyHint

                    objectName: "emptyHint"
                    anchors.centerIn: parent
                    width: parent.width - Kirigami.Units.gridUnit * 2
                    visible: list.count === 0
                    text: qsTr("No match")
                }
            }
        }

        onOpened: {
            filter.text = "";
            filter.forceActiveFocus();
            list.currentIndex = Math.max(0, list.model.findIndex(option => option.value === picker.currentValue));
            list.positionViewAtIndex(list.currentIndex, ListView.Center);
        }
    }
}
