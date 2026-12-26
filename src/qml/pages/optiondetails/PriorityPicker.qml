pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

RowLayout {
    id: picker

    required property var choices
    required property string implicitChoice
    required property string shownPriority
    property bool reading: false

    signal picked(string priority)

    spacing: Kirigami.Units.largeSpacing

    SettingText {
        id: settingText
    }

    FilterPicker {
        objectName: "priorityBox"
        Layout.minimumWidth: Kirigami.Units.gridUnit * 12
        options: picker.choices.map(priority => ({
                    value: priority,
                    label: settingText.priorityLabel(priority),
                    hint: settingText.priorityHint(priority)
                }))
        enabled: !picker.reading
        currentValue: picker.shownPriority
        purpose: qsTr("Priority")

        onPicked: value => picker.picked(value === picker.implicitChoice ? "" : value)
    }

    Controls.Label {
        Layout.fillWidth: true
        text: picker.reading ? qsTr("Can be changed once the current value is known") : settingText.priorityHint(picker.shownPriority)
        wrapMode: Text.Wrap
        font: Kirigami.Theme.smallFont
        opacity: 0.75
    }
}
