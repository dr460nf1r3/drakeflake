pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

ColumnLayout {
    id: build

    required property var app
    readonly property alias patchSheet: patches
    readonly property var customise: build.app.customiseModel
    readonly property var draft: build.customise.draft
    readonly property var info: build.customise.info ?? ({})
    readonly property bool idle: build.customise.job.length === 0
    readonly property string extraNames: JSON.stringify(build.info.extras ?? [])
    // Text the model did not take, by the name of its field. The page keeps it, since this part goes with its tab.
    required property var refused

    signal unwrappedRequested
    signal extraTyped(string name, string text, string problem)

    function titleOf(name: string): string {
        switch (name) {
        case "configureFlags":
            return qsTr("More flags for configure");
        case "cmakeFlags":
            return qsTr("More flags for CMake");
        case "mesonFlags":
            return qsTr("More flags for Meson");
        case "NIX_CFLAGS_COMPILE":
            return qsTr("More flags for the compiler");
        case "buildInputs":
            return qsTr("More libraries (buildInputs)");
        default:
            return qsTr("More build tools (nativeBuildInputs)");
        }
    }

    function download(): void {
        if (!build.idle || urlField.text.trim().length === 0)
            return;

        patches.downloaded = true;
        build.customise.download_patch(urlField.text);
    }

    objectName: "buildChanges"
    spacing: Kirigami.Units.largeSpacing

    WrapperMessage {
        Layout.fillWidth: true
        visible: unwrapped.length > 0
        unwrapped: build.info.unwrapped || ""
        reachable: build.info.overlay !== "home"
        text: qsTr("This package only wraps %1. Patches and flags belong there.").arg(unwrapped)

        onUnwrappedRequested: build.unwrappedRequested()
    }

    SectionHeading {
        text: qsTr("Patches")
    }

    Controls.Label {
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        opacity: 0.75
        text: qsTr("The text of a patch is kept in your flake, next to the generated file.")
    }

    Repeater {
        model: build.draft.patches

        delegate: RowLayout {
            id: patchRow

            required property var modelData

            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            Controls.Label {
                Layout.fillWidth: true
                textFormat: Text.PlainText
                elide: Text.ElideMiddle
                font.family: Kirigami.Theme.fixedWidthFont.family
                text: (patchRow.modelData.lines === 1 ? qsTr("%1 (%2 line)") : qsTr("%1 (%2 lines)")).arg(patchRow.modelData.name).arg(patchRow.modelData.lines)
            }

            IconButton {
                text: qsTr("Remove %1").arg(patchRow.modelData.name)
                icon.name: "edit-delete"

                onClicked: build.customise.remove_patch(patchRow.modelData.name)
            }
        }
    }

    LabelButton {
        enabled: build.idle
        text: qsTr("Add a File…")
        icon.name: "document-open"

        onClicked: patchPicker.open()
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        Controls.TextField {
            id: urlField

            objectName: "patchUrl"
            Layout.fillWidth: true
            placeholderText: qsTr("Address of a .patch file or a pull request")
            Accessible.name: qsTr("Address of a patch")

            onAccepted: build.download()
        }

        LabelButton {
            objectName: "patchDownload"
            enabled: build.idle && urlField.text.trim().length > 0
            text: qsTr("Download…")
            icon.name: "download"

            onClicked: build.download()
        }
    }

    SectionHeading {
        visible: extras.count > 0
        text: qsTr("Flags and Dependencies")
    }

    Controls.Label {
        Layout.fillWidth: true
        visible: extras.count > 0
        wrapMode: Text.Wrap
        opacity: 0.75
        text: qsTr("One entry on each line. They are added to the ones nixpkgs sets.")
    }

    Repeater {
        id: extras

        // As text, because a new array after each key press would replace the field being typed in.
        model: JSON.parse(build.extraNames)

        delegate: ColumnLayout {
            id: extra

            required property var modelData

            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            FieldLabel {
                text: build.titleOf(extra.modelData.name)
            }

            MultiLineField {
                id: field

                readonly property string saved: build.draft.extras[extra.modelData.name] ?? ""

                function lines(): string {
                    return field.text.split("\n").map(line => line.trim()).filter(line => line.length > 0).join("\n");
                }

                function follow(): void {
                    if (!build.refused[extra.modelData.name] && field.lines() !== field.saved)
                        field.text = field.saved;
                }

                objectName: "extra-" + extra.modelData.name
                Layout.fillWidth: true
                implicitHeight: Kirigami.Units.gridUnit * 3
                font.family: Kirigami.Theme.fixedWidthFont.family
                purpose: build.titleOf(extra.modelData.name)
                placeholderText: extra.modelData.packages ? qsTr("Name in nixpkgs, such as zlib") : ""

                // Not a binding: the model drops empty lines, which would remove a line while it is typed.
                Component.onCompleted: text = build.refused[extra.modelData.name]?.text ?? field.saved
                onSavedChanged: Qt.callLater(field.follow)
                onTextEdited: text => {
                    const name = extra.modelData.name;
                    build.extraTyped(name, text, field.lines() === field.saved ? "" : build.customise.set_extra(name, text));
                }
            }
        }
    }

    ErrorMessage {
        objectName: "extraProblem"
        Layout.fillWidth: true
        problems: Object.values(build.refused).map(each => each.problem)
    }

    SectionHeading {
        visible: skipTests.visible
        text: qsTr("Tests")
    }

    Controls.CheckBox {
        id: skipTests

        objectName: "skipTests"
        Layout.fillWidth: true
        visible: build.info.tests === true || build.draft.skipTests === true
        text: qsTr("Skip the tests of the package")
        checked: build.draft.skipTests === true

        onToggled: build.customise.set_skip_tests(skipTests.checked)
    }

    PatchSheet {
        id: patches

        customise: build.customise
        themeName: build.app.highlightTheme
    }

    PortalPicker {
        id: patchPicker

        setupModel: build.app.setupModel
        purpose: "customise-patch"
        folder: false
        existing: true
        title: qsTr("Choose a Patch")
        nameFilters: [qsTr("Patches (*.patch *.diff)"), qsTr("All files (*)")]
        defaultSuffix: ""

        onPicked: path => {
            patches.downloaded = false;
            build.customise.read_patch(path);
        }
    }
}
