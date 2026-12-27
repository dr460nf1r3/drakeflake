pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "values.js" as Values

Kirigami.Dialog {
    id: sheet

    required property var customise
    required property var packages
    property var info: ({})
    // The same names as the kinds of `Argument` in Rust.
    property string kind: ""
    property string input: ""
    property string problem: ""
    readonly property bool isList: sheet.kind === "texts" || sheet.kind === "packages"
    readonly property bool complete: sheet.kind === "nothing" || sheet.kind === "text" || sheet.isList || sheet.input.trim().length > 0

    function show(name: string): void {
        sheet.info = sheet.customise.argument(name);

        if (!sheet.info)
            return;

        const start = Values.start(sheet.info);
        sheet.kind = start.kind;
        sheet.input = start.input;
        sheet.problem = "";
        packageChoice.reset();
        sheet.open();
    }

    function setKind(kind: string): void {
        sheet.kind = kind;
        sheet.problem = "";
        sheet.input = "";
    }

    function use(): void {
        sheet.problem = sheet.customise.set_argument(sheet.info.name, sheet.kind, Values.parse(sheet.kind, sheet.input));

        if (sheet.problem.length === 0)
            sheet.close();
    }

    objectName: "argumentSheet"
    title: sheet.info?.name ?? ""
    preferredWidth: Kirigami.Units.gridUnit * 34
    padding: Kirigami.Units.largeSpacing
    standardButtons: Kirigami.Dialog.NoButton

    customFooterActions: [
        Kirigami.Action {
            text: qsTr("Use")
            icon.name: "dialog-ok-apply"
            enabled: sheet.complete

            onTriggered: sheet.use()
        },
        Kirigami.Action {
            text: qsTr("Cancel")
            icon.name: "dialog-cancel"

            onTriggered: sheet.close()
        }
    ]

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Controls.Label {
            Layout.fillWidth: true
            Layout.preferredWidth: Kirigami.Units.gridUnit * 34
            visible: text.length > 0
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: sheet.info?.note ?? ""
        }

        Controls.Label {
            Layout.fillWidth: true
            Layout.preferredWidth: Kirigami.Units.gridUnit * 34
            visible: (sheet.info?.current ?? "").length > 0
            textFormat: Text.PlainText
            wrapMode: Text.WrapAnywhere
            opacity: 0.75
            text: sheet.info?.computed ? qsTr("nixpkgs decides with: %1").arg(sheet.info.current) : qsTr("nixpkgs uses: %1").arg(sheet.info?.current ?? "")
        }

        InlineMessage {
            Layout.fillWidth: true
            visible: (sheet.info?.related ?? "").length > 0
            type: Kirigami.MessageType.Information
            text: qsTr("The package only uses this with %1. Look at both.").arg(sheet.info?.related ?? "")
        }

        FieldLabel {
            text: qsTr("Value:")
        }

        FilterPicker {
            objectName: "argumentKind"
            Layout.fillWidth: true
            options: Values.kinds(sheet.info)
            currentValue: sheet.kind
            purpose: qsTr("Value")

            onPicked: value => sheet.setKind(value)
        }

        PackageChoice {
            id: packageChoice

            objectName: "argumentPackages"
            Layout.fillWidth: true
            visible: sheet.kind === "package" || sheet.kind === "packages"
            packages: sheet.packages
            suggestions: sheet.info?.suggestions ?? []
            attr: sheet.kind === "package" ? sheet.input : ""

            onPicked: attr => sheet.input = sheet.kind === "package" ? attr : (sheet.input.trim() + "\n" + attr).trim()
        }

        FilterPicker {
            Layout.fillWidth: true
            visible: sheet.kind === "text" && options.length > 0
            options: (sheet.info?.choices ?? []).map(choice => ({
                        label: choice,
                        value: choice
                    }))
            currentValue: sheet.input
            displayText: sheet.input.length > 0 ? sheet.input : qsTr("Choose a value")
            purpose: sheet.info?.name ?? ""

            onPicked: value => sheet.input = value
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: sheet.kind === "package"
            wrapMode: Text.Wrap
            font: Kirigami.Theme.smallFont
            opacity: 0.75
            text: qsTr("The name of the package in nixpkgs, as the Packages page shows it. A click on a package above fills it in.")
        }

        Controls.TextField {
            id: lineField

            Layout.fillWidth: true
            visible: ["package", "text", "number"].includes(sheet.kind)
            text: sheet.input
            placeholderText: sheet.kind === "package" ? qsTr("For example hello") : ""
            inputMethodHints: sheet.kind === "number" ? Qt.ImhFormattedNumbersOnly : Qt.ImhNone
            Accessible.name: qsTr("Value")

            onTextEdited: sheet.input = lineField.text
            onAccepted: {
                if (sheet.complete)
                    sheet.use();
            }
        }

        MultiLineField {
            Layout.fillWidth: true
            visible: sheet.isList || sheet.kind === "expression"
            text: sheet.input
            font.family: Kirigami.Theme.fixedWidthFont.family
            placeholderText: sheet.isList ? qsTr("One entry on each line") : qsTr("A Nix expression, for example pkgs.hello")
            purpose: qsTr("Value")

            onTextEdited: text => sheet.input = text
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: sheet.kind === "nothing"
            wrapMode: Text.Wrap
            text: qsTr("The package is built without it.")
        }

        ErrorMessage {
            Layout.fillWidth: true
            problem: sheet.problem
        }
    }
}
