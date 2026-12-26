pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

SearchHeader {
    id: header

    required property var app
    required property string attr
    required property string view
    readonly property var customise: header.app.customiseModel
    readonly property var info: header.customise.info
    readonly property var draft: header.customise.draft
    readonly property bool hasArguments: (header.info?.arguments ?? 0) > 0
    property bool testing: false

    signal viewPicked(string view)
    signal unwrappedRequested
    signal pullRequested(int number)

    clear: header.app.vibrancy

    // The model forgets both when it opens another package.
    onAttrChanged: {
        searchField.text = "";
        showAll.checked = false;
        header.testing = false;
    }

    ViewTabs {
        objectName: "customiseTabs"
        Layout.fillWidth: true
        visible: header.info !== null
        current: header.view
        hidden: header.hasArguments ? [] : ["arguments"]
        views: [
            {
                name: "arguments",
                title: qsTr("Arguments"),
                icon: "configure"
            },
            {
                name: "build",
                title: qsTr("Patches and Flags"),
                icon: "run-build"
            },
            {
                name: "source",
                title: qsTr("Version and Source"),
                icon: "package"
            }
        ]

        onPicked: name => header.viewPicked(name)
    }

    RowLayout {
        Layout.fillWidth: true
        visible: header.info !== null
        spacing: Kirigami.Units.largeSpacing

        Controls.Label {
            text: qsTr("Use it for")
        }

        FilterPicker {
            objectName: "customiseScope"
            Layout.fillWidth: true
            enabled: header.info?.overlay === "works"
            purpose: qsTr("Use it for")
            options: [
                {
                    label: qsTr("Only this package"),
                    value: false,
                    hint: qsTr("Packages that depend on it keep the one of nixpkgs")
                },
                {
                    label: qsTr("Everywhere (overlay)"),
                    value: true,
                    hint: qsTr("Everything that depends on it is built again on this machine")
                }
            ]
            currentValue: header.draft.everywhere

            onPicked: value => header.customise.set_everywhere(value)
        }
    }

    Controls.Label {
        objectName: "customiseScopeNote"
        Layout.fillWidth: true
        visible: text.length > 0
        wrapMode: Text.Wrap
        font: Kirigami.Theme.smallFont
        opacity: 0.75
        text: {
            if (header.info?.overlay === "part-of-set")
                return qsTr("A package of a set can only be customised for itself.");

            if (header.info?.overlay === "refused")
                return qsTr("Your flake creates its packages itself, so NixOS cannot add an overlay.");

            if (header.info?.overlay === "home")
                return qsTr("In a home, only the package itself can be changed.");

            return "";
        }
    }

    Controls.Label {
        objectName: "customiseBuildTime"
        Layout.fillWidth: true
        visible: !header.draft.empty && text.length > 0
        wrapMode: Text.Wrap
        text: {
            const upstream = header.info?.upstream;

            if (upstream?.took)
                return qsTr("The last build on this machine took %1.").arg(Helpers.duration(upstream.took));

            return upstream?.slow ? qsTr("Packages of this kind build for hours on most machines.") : "";
        }
    }

    RowLayout {
        Layout.fillWidth: true
        visible: header.view === "arguments" && header.hasArguments
        spacing: Kirigami.Units.largeSpacing

        DebouncedSearchField {
            id: searchField

            Layout.fillWidth: true
            placeholderText: qsTr("Search arguments…")

            onQueryCommitted: query => header.customise.search(query)
        }

        Controls.CheckBox {
            id: showAll

            objectName: "argumentShowAll"
            visible: (header.info?.others ?? 0) > 0
            text: qsTr("Show all arguments")

            onToggled: header.customise.set_show_all(showAll.checked)
        }
    }

    WrapperMessage {
        objectName: "customiseWrapper"
        Layout.fillWidth: true
        visible: header.view === "arguments" && unwrapped.length > 0
        unwrapped: header.info?.unwrapped || ""
        reachable: header.info?.overlay !== "home"
        text: qsTr("These are the arguments of the wrapper. The program itself is %1.").arg(unwrapped)

        onUnwrappedRequested: header.unwrappedRequested()
    }

    Kirigami.InlineMessage {
        Layout.fillWidth: true
        visible: /^python3\d*$/.test(header.attr)
        type: Kirigami.MessageType.Information
        text: qsTr("A Python with modules (python3.withPackages) cannot be made here yet. Set it as an option with a Nix expression.")
    }

    RowLayout {
        Layout.fillWidth: true
        visible: header.info !== null && header.customise.job.length > 0
        spacing: Kirigami.Units.largeSpacing

        Controls.BusyIndicator {
            Layout.preferredWidth: Kirigami.Units.iconSizes.small
            Layout.preferredHeight: Kirigami.Units.iconSizes.small
            running: parent.visible
        }

        Controls.Label {
            Layout.fillWidth: true
            text: {
                switch (header.customise.job) {
                case "patch":
                    return qsTr("Reading the patch…");
                case "versions":
                    return qsTr("Reading the tags…");
                case "source":
                    return qsTr("Downloading the source…");
                default:
                    return qsTr("Checking the customised package…");
                }
            }
        }
    }

    ErrorMessage {
        objectName: "customiseError"
        Layout.fillWidth: true
        visible: header.info !== null && problem.length > 0
        problem: header.customise.culprit.length > 0 ? Helpers.fill(qsTr("%1: %2"), header.customise.culprit, header.customise.error) : header.customise.error

        actions: [
            Kirigami.Action {
                text: qsTr("Use a Package From This…")
                icon.name: "vcs-merge-request"
                visible: header.customise.recipe > 0

                onTriggered: header.pullRequested(header.customise.recipe)
            },
            Kirigami.Action {
                text: qsTr("Dismiss")
                icon.name: "dialog-close"
                displayHint: Kirigami.DisplayHint.IconOnly

                onTriggered: header.customise.dismiss()
            }
        ]
    }

    Kirigami.InlineMessage {
        objectName: "customiseChecked"
        Layout.fillWidth: true
        visible: header.customise.checked
        type: Kirigami.MessageType.Positive
        text: {
            const checked = qsTr("Nix accepts this. Only a build shows whether it works, and Test Build does that before you stage. It is built on this machine, because no cache has it.");
            const rebuilds = header.customise.rebuilds;
            return rebuilds ? checked + " " + Helpers.fill(qsTr("The overlay changes %1 of %2 installed packages."), rebuilds.rebuilt, rebuilds.packages) : checked;
        }
    }

    Kirigami.InlineMessage {
        objectName: "customiseTesting"
        Layout.fillWidth: true
        visible: header.testing
        type: Kirigami.MessageType.Information
        text: qsTr("The package is built on this machine, because no cache has it. The Console shows the progress.")

        actions: [
            Kirigami.Action {
                text: qsTr("Dismiss")
                icon.name: "dialog-close"
                displayHint: Kirigami.DisplayHint.IconOnly

                onTriggered: header.testing = false
            }
        ]
    }
}
