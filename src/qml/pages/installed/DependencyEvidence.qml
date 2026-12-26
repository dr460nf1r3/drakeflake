pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

ColumnLayout {
    id: view

    required property string evidence
    required property string answer

    signal cancelled

    RowLayout {
        visible: view.evidence === "asking"
        spacing: Kirigami.Units.largeSpacing

        Controls.BusyIndicator {
            Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
            Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
            running: parent.visible
        }

        Controls.Label {
            text: qsTr("Nix reads the files of the package…")
        }

        LabelButton {
            objectName: "evidenceCancel"
            text: qsTr("Cancel")
            icon.name: "process-stop"

            onClicked: view.cancelled()
        }
    }

    CodeBlock {
        objectName: "evidenceText"
        Layout.fillWidth: true
        visible: view.evidence === "found"
        highlightNix: false
        text: view.answer
    }

    ErrorMessage {
        objectName: "evidenceError"
        Layout.fillWidth: true
        problem: view.evidence === "failed" ? view.answer : ""
    }
}
