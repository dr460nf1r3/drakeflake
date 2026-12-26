pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

// The rows of the arguments follow below it, in the list of the page.
ColumnLayout {
    id: view

    required property CustomiseSession session
    readonly property var customise: view.session.customise
    readonly property var info: view.session.info
    readonly property var draft: view.session.draft
    readonly property string shown: view.session.view
    readonly property bool hasArguments: (view.info?.arguments ?? 0) > 0

    signal channelRequested
    signal pullRequested(int number)

    spacing: Kirigami.Units.largeSpacing

    // The model forgets both when it opens another package.
    Connections {
        function onOpenedChanged(): void {
            searchField.text = "";
            showAll.checked = false;
        }

        target: view.session
    }

    ViewTabs {
        objectName: "customiseTabs"
        Layout.fillWidth: true
        visible: view.info !== null
        current: view.shown
        hidden: view.hasArguments ? [] : ["arguments"]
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

        onPicked: name => view.session.picked = name
    }

    RowLayout {
        Layout.fillWidth: true
        visible: view.info !== null
        spacing: Kirigami.Units.largeSpacing

        Controls.Label {
            text: qsTr("Use it for")
        }

        FilterPicker {
            objectName: "customiseScope"
            Layout.fillWidth: true
            enabled: view.info?.overlay === "works"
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
            currentValue: view.draft.everywhere

            onPicked: value => view.customise.set_everywhere(value)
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
            if (view.info?.overlay === "part-of-set")
                return qsTr("A package of a set can only be customised for itself.");

            if (view.info?.overlay === "refused")
                return qsTr("Your flake creates its packages itself, so NixOS cannot add an overlay.");

            if (view.info?.overlay === "home")
                return qsTr("In a home, only the package itself can be changed.");

            return "";
        }
    }

    Controls.Label {
        objectName: "customiseBuildTime"
        Layout.fillWidth: true
        visible: !view.draft.empty && text.length > 0
        wrapMode: Text.Wrap
        text: {
            const upstream = view.info?.upstream;

            if (upstream?.took)
                return qsTr("The last build on this machine took %1.").arg(Helpers.duration(upstream.took));

            return upstream?.slow ? qsTr("Packages of this kind build for hours on most machines.") : "";
        }
    }

    RowLayout {
        Layout.fillWidth: true
        visible: view.shown === "arguments" && view.hasArguments
        spacing: Kirigami.Units.largeSpacing

        DebouncedSearchField {
            id: searchField

            Layout.fillWidth: true
            placeholderText: qsTr("Search arguments…")

            onQueryCommitted: query => view.customise.search(query)
        }

        Controls.CheckBox {
            id: showAll

            objectName: "argumentShowAll"
            visible: (view.info?.others ?? 0) > 0
            text: qsTr("Show all arguments")

            onToggled: view.customise.set_show_all(showAll.checked)
        }
    }

    WrapperMessage {
        objectName: "customiseWrapper"
        Layout.fillWidth: true
        visible: view.shown === "arguments" && unwrapped.length > 0
        unwrapped: view.info?.unwrapped || ""
        reachable: view.info?.overlay !== "home"
        text: qsTr("These are the arguments of the wrapper. The program itself is %1.").arg(unwrapped)

        onUnwrappedRequested: view.session.openUnwrapped()
    }

    Kirigami.InlineMessage {
        Layout.fillWidth: true
        visible: /^python3\d*$/.test(view.session.opened)
        type: Kirigami.MessageType.Information
        text: qsTr("A Python with modules (python3.withPackages) cannot be made here yet. Set it as an option with a Nix expression.")
    }

    RowLayout {
        Layout.fillWidth: true
        visible: view.info !== null && view.customise.job.length > 0
        spacing: Kirigami.Units.largeSpacing

        Controls.BusyIndicator {
            Layout.preferredWidth: Kirigami.Units.iconSizes.small
            Layout.preferredHeight: Kirigami.Units.iconSizes.small
            running: parent.visible
        }

        Controls.Label {
            Layout.fillWidth: true
            text: {
                switch (view.customise.job) {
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
        visible: view.info !== null && problem.length > 0
        problem: view.customise.culprit.length > 0 ? Helpers.fill(qsTr("%1: %2"), view.customise.culprit, view.customise.error) : view.customise.error

        actions: [
            Kirigami.Action {
                text: qsTr("Use a Package From This…")
                icon.name: "vcs-merge-request"
                visible: view.customise.recipe > 0

                onTriggered: view.pullRequested(view.customise.recipe)
            },
            Kirigami.Action {
                text: qsTr("Dismiss")
                icon.name: "dialog-close"
                displayHint: Kirigami.DisplayHint.IconOnly

                onTriggered: view.customise.dismiss()
            }
        ]
    }

    Kirigami.InlineMessage {
        objectName: "customiseChecked"
        Layout.fillWidth: true
        visible: view.customise.checked
        type: Kirigami.MessageType.Positive
        text: {
            const checked = qsTr("Nix accepts this. Only a build shows whether it works, and Test Build does that before you stage. It is built on this machine, because no cache has it.");
            const rebuilds = view.customise.rebuilds;
            return rebuilds ? checked + " " + Helpers.fill(qsTr("The overlay changes %1 of %2 installed packages."), rebuilds.rebuilt, rebuilds.packages) : checked;
        }
    }

    Kirigami.InlineMessage {
        objectName: "customiseTesting"
        Layout.fillWidth: true
        visible: view.session.testing
        type: Kirigami.MessageType.Information
        text: qsTr("The package is built on this machine, because no cache has it. The Console shows the progress.")

        actions: [
            Kirigami.Action {
                text: qsTr("Dismiss")
                icon.name: "dialog-close"
                displayHint: Kirigami.DisplayHint.IconOnly

                onTriggered: view.session.testing = false
            }
        ]
    }

    Loader {
        Layout.fillWidth: true
        active: view.info !== null && view.shown === "build"
        visible: active

        sourceComponent: BuildChanges {
            app: view.session.app
            refused: view.session.refused

            onExtraTyped: (name, text, problem) => view.session.keepTyped(name, text, problem)
            onUnwrappedRequested: view.session.openUnwrapped()
        }
    }

    Loader {
        Layout.fillWidth: true
        active: view.info !== null && view.shown === "source"
        visible: active

        sourceComponent: SourceChanges {
            customise: view.customise

            onChannelRequested: view.channelRequested()
        }
    }

    LoadingMessage {
        objectName: "customisePlaceholder"
        Layout.fillWidth: true
        Layout.margins: Kirigami.Units.gridUnit * 2
        visible: view.info === null || (view.shown === "arguments" && view.session.rows.count === 0)
        busy: view.customise.job === "load"
        icon.name: {
            if (view.customise.job === "load")
                return "";

            return view.info === null ? "data-error" : "search";
        }
        text: {
            if (view.customise.job === "load")
                return qsTr("Reading the arguments…");

            return view.info === null ? qsTr("The package cannot be read") : qsTr("No matching argument");
        }
        explanation: view.info === null ? Helpers.richText(view.customise.error) : ""
    }
}
