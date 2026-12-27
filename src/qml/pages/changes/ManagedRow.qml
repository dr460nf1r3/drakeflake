pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "exceptions.js" as Exceptions
import "../ownfiles"
import "../packages/places.js" as Places

RowLayout {
    id: entry

    required property var app
    required property var modelData

    signal removeRequested

    Layout.fillWidth: true
    spacing: Kirigami.Units.largeSpacing

    Kirigami.Icon {
        source: entry.modelData.kind === "package" ? "package" : "configure"
        Layout.preferredWidth: Kirigami.Units.iconSizes.small
        Layout.preferredHeight: Kirigami.Units.iconSizes.small
    }

    Controls.Label {
        Layout.fillWidth: true
        textFormat: Text.PlainText
        text: entry.modelData.value.length === 0 ? Exceptions.nameOf(entry.modelData.kind, entry.modelData.name) : entry.modelData.kind === "customised" ? Helpers.fill(qsTr("%1 with %2"), entry.modelData.name, entry.modelData.value) : entry.modelData.kind === "package" ? qsTr("%1 from %2").arg(entry.modelData.name).arg(entry.modelData.value) : entry.modelData.adds ? Helpers.fill(qsTr("%1 adds %2"), entry.modelData.name, entry.modelData.value) : entry.modelData.name + " = " + entry.modelData.value
        font.family: Kirigami.Theme.fixedWidthFont.family
        elide: Text.ElideRight
    }

    Tag {
        visible: entry.modelData.place.length > 0
        text: Places.tagLabel(entry.modelData.place, false)
        tone: "info"
    }

    ManagedActions {
        app: entry.app
        setting: entry.modelData

        onRemoveRequested: entry.removeRequested()
    }
}
