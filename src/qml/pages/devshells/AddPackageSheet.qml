pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../main/helpers.js" as Helpers

Kirigami.Dialog {
    id: sheet

    required property var packages
    property string shell: ""

    signal picked(string shell, string attr)

    function show(shell: string): void {
        sheet.shell = shell;
        search.reset();
        sheet.open();
    }

    objectName: "addPackageSheet"
    title: qsTr("Add a Package")
    preferredWidth: Kirigami.Units.gridUnit * 34
    padding: Kirigami.Units.largeSpacing
    standardButtons: Kirigami.Dialog.Cancel

    ColumnLayout {
        spacing: Kirigami.Units.smallSpacing

        // The name comes from the project.
        Controls.Label {
            Layout.fillWidth: true
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: Helpers.fill(qsTr("It is added to the shell %1."), sheet.shell)
        }

        ShellPackageSearch {
            id: search

            Layout.fillWidth: true
            Layout.preferredWidth: Kirigami.Units.gridUnit * 32
            packages: sheet.packages

            onPicked: attr => {
                sheet.close();
                sheet.picked(sheet.shell, attr);
            }
        }
    }
}
