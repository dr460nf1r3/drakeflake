pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../../main/kinds.js" as Kinds
import "../ownfiles/open.js" as OwnFiles

ColumnLayout {
    id: section

    required property var app
    required property var info
    readonly property var ownModel: section.app.ownFilesModel ?? null
    readonly property var own: section.ownModel?.view ?? null
    readonly property var ownFiles: (section.info.locations || []).filter(location => location.local).map(location => location.file)
    // Looked at again after a write.
    readonly property string wanted: [section.info.name, section.own?.outcome.state, ...section.ownFiles].join("\n")

    signal evaluateRequested
    signal openLocation(string file, int line)

    function lookAtFiles(): void {
        if (section.ownModel)
            section.ownModel.look_at(section.info.name, section.info.type, section.ownFiles);
    }

    spacing: Kirigami.Units.largeSpacing

    onWantedChanged: Qt.callLater(section.lookAtFiles)
    Component.onCompleted: section.lookAtFiles()

    SectionHeading {
        text: qsTr("Current Value")
    }

    RowLayout {
        id: loading

        Layout.fillWidth: true
        // The height of a value on one line, so nothing below moves when it arrives.
        Layout.preferredHeight: valueBlock.implicitHeight
        visible: section.info.valueState === Kinds.valueLoading
        spacing: Kirigami.Units.smallSpacing

        Controls.BusyIndicator {
            running: loading.visible
            Layout.preferredWidth: Kirigami.Units.iconSizes.sizeForLabels
            Layout.preferredHeight: Kirigami.Units.iconSizes.sizeForLabels
        }

        Controls.Label {
            Layout.fillWidth: true
            text: qsTr("Evaluating your configuration…")
            opacity: 0.75
        }
    }

    CodeBlock {
        id: valueBlock

        Layout.fillWidth: true
        themeName: section.app.highlightTheme
        visible: section.info.valueState === Kinds.valueReady
        // With some fonts an empty text is lower than one line.
        text: section.info.valueDisplay || " "
    }

    InlineMessage {
        Layout.fillWidth: true
        visible: section.info.valueState === Kinds.valueError
        type: Kirigami.MessageType.Warning
        text: Helpers.richText(section.info.valueError || "")

        actions: [
            Kirigami.Action {
                text: qsTr("Try Again")
                icon.name: "view-refresh"

                onTriggered: section.evaluateRequested()
            }
        ]
    }

    LabelButton {
        visible: section.info.valueState === Kinds.valueUnknown
        text: qsTr("Evaluate Current Value")
        icon.name: "run-build"

        onClicked: section.evaluateRequested()
    }

    LocationList {
        id: locationList

        Layout.fillWidth: true
        visible: locationList.locations.length > 0
        locations: section.info.locations || []
        places: section.own?.option === section.info.name ? section.own.places : ({})

        onOpened: (file, line) => section.openLocation(file, line)
        onChangeRequested: (location, input) => OwnFiles.change(section.app, section.info, location, input)
        onExpressionRequested: (location, expression) => OwnFiles.editExpression(section.app, section.info.name, location, expression)
        onRemovalRequested: location => OwnFiles.remove(section.app, section.info.name, location)
    }
}
