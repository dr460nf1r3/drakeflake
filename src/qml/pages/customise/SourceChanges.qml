pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

ColumnLayout {
    id: part

    required property var customise
    readonly property var draft: part.customise.draft
    readonly property var upstream: part.customise.info?.upstream ?? ({})
    readonly property var chosen: part.draft.source
    readonly property bool idle: part.customise.job.length === 0
    readonly property bool possible: !!part.upstream.repo && !part.upstream.refusal
    // An update of nixpkgs can drop a patch that is still switched off here.
    readonly property list<string> patches: {
        const known = part.upstream.patches ?? [];
        return known.concat(part.draft.dropped.filter(name => !known.includes(name)));
    }

    signal channelRequested

    function refusalText(): string {
        switch (part.upstream.refusal?.kind) {
        case "second-hash":
            return Helpers.fill(qsTr("The version cannot be changed here. The package has a second hash (%1) for what it downloads during the build, and only a build tells the new one."), part.upstream.refusal.attribute);
        case "not-github":
            return qsTr("The version cannot be changed here. The source does not come from GitHub.");
        case "special":
            return qsTr("The version cannot be changed here. nixpkgs downloads the source in a special way, for example with submodules.");
        default:
            return "";
        }
    }

    function download(): void {
        if (part.idle && versionField.text.trim().length > 0)
            part.customise.fetch_version(versionField.text);
    }

    objectName: "sourceChanges"
    spacing: Kirigami.Units.largeSpacing

    SectionHeading {
        text: qsTr("Newer in nixpkgs")
    }

    Controls.Label {
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        opacity: 0.75
        text: qsTr("Look here first. Another channel or a pull request of nixpkgs has the build steps that belong to the version, and often a finished build.")
    }

    LabelButton {
        objectName: "sourceChannel"
        text: qsTr("Take From Another Channel…")
        icon.name: "vcs-merge-request"

        onClicked: part.channelRequested()
    }

    SectionHeading {
        text: qsTr("Another Version")
    }

    Controls.Label {
        objectName: "sourcePresent"
        Layout.fillWidth: true
        visible: !!part.upstream.repo
        textFormat: Text.PlainText
        wrapMode: Text.WrapAtWordBoundaryOrAnywhere
        text: Helpers.fill(qsTr("nixpkgs builds %1 from %2, tag or commit %3."), part.customise.info?.version ?? "", "github.com/" + part.upstream.repo, part.upstream.at ?? "")
    }

    Kirigami.InlineMessage {
        objectName: "sourceRefusal"
        Layout.fillWidth: true
        visible: !!part.upstream.refusal
        type: Kirigami.MessageType.Information
        text: Helpers.richText(part.refusalText())
    }

    Controls.Label {
        Layout.fillWidth: true
        visible: part.possible
        wrapMode: Text.Wrap
        opacity: 0.75
        text: qsTr("The new source is built with the steps of the old version. This fails when the program needs something new.")
    }

    RowLayout {
        Layout.fillWidth: true
        visible: part.possible
        spacing: Kirigami.Units.smallSpacing

        Controls.TextField {
            id: versionField

            objectName: "sourceVersion"
            Layout.fillWidth: true
            placeholderText: qsTr("Tag or commit")
            Accessible.name: qsTr("Tag or commit")

            onAccepted: part.download()
        }

        LabelButton {
            objectName: "sourceFind"
            visible: part.customise.versions.length === 0
            enabled: part.idle
            text: qsTr("Find Versions")
            icon.name: "search"

            onClicked: part.customise.find_versions()
        }

        FilterPicker {
            objectName: "sourceVersions"
            visible: part.customise.versions.length > 0
            purpose: qsTr("Version")
            displayText: currentLabel || qsTr("Choose a Version")
            options: part.customise.versions.map(found => ({
                        label: found.version,
                        value: found.tag,
                        hint: found.tag === part.upstream.at ? qsTr("The version of nixpkgs") : ""
                    }))
            currentValue: versionField.text

            onPicked: tag => versionField.text = tag
        }

        LabelButton {
            objectName: "sourceDownload"
            enabled: part.idle && versionField.text.trim().length > 0
            text: qsTr("Download Source")
            icon.name: "download"

            onClicked: part.download()
        }
    }

    ColumnLayout {
        Layout.fillWidth: true
        visible: !!part.chosen
        spacing: Kirigami.Units.smallSpacing

        Controls.Label {
            objectName: "sourceChosen"
            Layout.fillWidth: true
            textFormat: Text.PlainText
            wrapMode: Text.WrapAnywhere
            text: {
                if (!part.chosen)
                    return "";

                const size = part.chosen.bytes === null ? "" : "\n" + qsTr("Size: %1").arg(Helpers.size(part.chosen.bytes));
                return Helpers.fill(qsTr("Version: %1"), part.chosen.version) + "\n" + Helpers.fill(qsTr("Source: %1"), part.chosen.address) + size + "\n" + Helpers.fill(qsTr("Hash: %1"), part.chosen.hash);
            }
        }

        Controls.Label {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            opacity: 0.75
            text: qsTr("The hash only proves that the source stays the same. It does not tell whether the source is safe.")
        }

        LabelButton {
            objectName: "sourceBack"
            text: qsTr("Back to the Version of nixpkgs")
            icon.name: "edit-undo"

            onClicked: part.customise.drop_version()
        }
    }

    SectionHeading {
        visible: part.patches.length > 0
        text: qsTr("Patches From nixpkgs")
    }

    Controls.Label {
        Layout.fillWidth: true
        visible: part.patches.length > 0
        wrapMode: Text.Wrap
        opacity: 0.75
        text: qsTr("Switch a patch off when the build log says that it does not apply. A newer version often has the fix already.")
    }

    Repeater {
        // Only the count, because new rows after each switch would take the focus away.
        model: part.patches.length

        delegate: Controls.CheckBox {
            id: kept

            required property int index
            readonly property string name: part.patches[kept.index] ?? ""

            objectName: "nixpkgsPatch"
            Layout.fillWidth: true
            text: kept.name
            checked: !part.draft.dropped.includes(kept.name)

            onToggled: part.customise.keep_patch(kept.name, kept.checked)
        }
    }
}
