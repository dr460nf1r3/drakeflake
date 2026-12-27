pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/helpers.js" as Helpers
import "actions"
import "actions/formats.js" as Formats
import "../main/sections.js" as Sections
import "actions/recommendations.js" as Recommendations
import "../main/kinds.js" as Kinds

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var system: page.app.systemModel
    readonly property var generationsModel: page.app.generationsModel
    readonly property var imagesModel: page.app.imagesModel
    readonly property bool canImage: page.system.capabilities.images
    readonly property var inputsModel: page.app.inputsModel
    readonly property var formats: page.imagesModel.formats
    readonly property var labels: Formats.labels()
    property string format: "iso"
    readonly property string target: page.system.flake + "#" + page.system.host
    property string imageHost: ""
    readonly property string shownHost: page.imageHost.length > 0 ? page.imageHost : page.system.host
    readonly property var hostList: page.system.hosts.filter(host => host.kind === "nixos")
    readonly property string lastFormat: page.labels[page.imagesModel.format] || page.imagesModel.format
    readonly property bool startable: Formats.startable(page.imagesModel.file)

    // Replaced only when they change: rebuilding mid-use destroys the buttons and Breeze logs "Value is null".
    property var shownRecommendations: []
    property string followError: ""
    readonly property var recommendations: {
        void page.app.optionModel.revision;
        void page.app.changeModel.revision;
        void page.app.packageModel.revision;

        if (!page.app.optionModel.values_ready)
            return [];

        const generations = page.system.capabilities.generations ? page.generationsModel.generations.length : 0;
        const touched = page.app.optionModel.recommendation_options().filter(name => page.app.changeModel.option_state(name) !== "");

        if (page.app.packageModel.details("nh")?.installed)
            touched.push("programs.nh.enable");

        return page.app.optionModel.recommendations(generations, page.nixpkgsDays(), touched);
    }

    function nixpkgsDays(): int {
        const nixpkgs = page.inputsModel.inputs.find(input => input.name === "nixpkgs");
        return Helpers.hasDate(nixpkgs?.last_modified) && !nixpkgs.pinned ? Helpers.ageInDays(nixpkgs.last_modified) : 0;
    }

    function requestValues(): void {
        if (!page.app.optionModel.values_ready)
            return;

        for (const name of page.app.optionModel.recommendation_options()) {
            if (page.app.optionModel.details(name).valueState === Kinds.valueUnknown)
                page.app.optionModel.request_value(name);
        }
    }

    function follow(item: var): void {
        page.followError = "";

        if (item.option) {
            const errors = [];

            if (item.also) {
                const extraError = page.app.changeModel.stage_option(item.also.option, item.also.type, item.also.input);
                if (extraError.length > 0)
                    errors.push(qsTr("%1: %2").arg(item.also.option).arg(extraError));
            }

            const details = page.app.optionModel.details(item.option);
            const error = page.app.changeModel.stage_option(item.option, details.type, item.input);
            if (error.length > 0)
                errors.push(qsTr("%1: %2").arg(item.option).arg(error));

            page.followError = errors.join("\n");
        } else if (item.search) {
            page.app.optionQuery = item.search;
            page.app.showOption(item.search);
        } else if (item.section) {
            page.app.showSection(item.section);
        }
    }

    title: qsTr("Actions")
    padding: Kirigami.Units.largeSpacing

    actions: Kirigami.Action {
        text: qsTr("Refresh")
        icon.name: "view-refresh"
        displayHint: Kirigami.DisplayHint.IconOnly
        enabled: page.system.target_ready && !page.app.hardwareModel.loading
        tooltip: qsTr("Read the hardware and the generations again")

        onTriggered: {
            page.app.hardwareModel.load();
            page.generationsModel.load_generations();
        }
    }

    onRecommendationsChanged: {
        if (JSON.stringify(page.recommendations) !== JSON.stringify(page.shownRecommendations))
            page.shownRecommendations = page.recommendations;
    }
    onTargetChanged: {
        page.imageHost = "";
        vmSection.picked = "";
    }
    Component.onCompleted: {
        page.shownRecommendations = page.recommendations;
        page.generationsModel.load_generations();
        page.requestValues();

        if (page.inputsModel.inputs.length === 0)
            page.inputsModel.load(false);
    }

    PageLoad {
        owner: page
        targetReady: page.system.target_ready
        running: page.system.running

        onLoad: page.app.hardwareModel.load()
    }

    PageLoad {
        owner: page
        targetReady: page.system.target_ready
        loaded: !page.canImage || page.formats.length > 0 || page.imagesModel.loading

        onLoad: page.imagesModel.load_formats(page.imageHost)
    }

    Connections {
        function onState_changed(): void {
            page.requestValues();
        }

        target: page.app.optionModel
    }

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        SectionHeading {
            Layout.topMargin: 0
            text: qsTr("Recommendations")
        }

        InlineMessage {
            Layout.fillWidth: true
            objectName: "recommendationError"
            visible: page.followError.length > 0
            type: Kirigami.MessageType.Error
            text: page.followError.split("\n").map(line => Helpers.richText(line)).join("<br>")

            // The built-in close button writes `visible` and ends its binding.
            actions: [
                Kirigami.Action {
                    text: qsTr("Dismiss")
                    icon.name: "dialog-close"
                    displayHint: Kirigami.DisplayHint.IconOnly

                    onTriggered: page.followError = ""
                }
            ]
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: page.shownRecommendations.length === 0
            opacity: 0.75
            wrapMode: Text.Wrap
            textFormat: Text.PlainText
            text: page.app.optionModel.values_ready ? qsTr("Nothing to recommend: your configuration already does all of this.") : qsTr("Recommendations appear once the current values are evaluated.")
        }

        Repeater {
            model: page.shownRecommendations

            delegate: SuggestionCard {
                id: suggestion

                required property var modelData
                readonly property var texts: Recommendations.describe(suggestion.modelData)

                Layout.fillWidth: true
                title: suggestion.texts.title
                description: suggestion.texts.text
                button.objectName: "followRecommendation"
                button.text: suggestion.modelData.option ? qsTr("Stage") : suggestion.modelData.search ? qsTr("Show Them") : qsTr("Open %1").arg(Sections.title(suggestion.modelData.section))
                button.icon.name: suggestion.modelData.option ? "list-add" : "go-next"

                onFollowed: page.follow(suggestion.modelData)
            }
        }

        HardwareCheck {
            Layout.fillWidth: true
            app: page.app
            severalSystems: page.hostList.length > 1
        }

        SectionHeading {
            visible: page.canImage
            text: qsTr("Create Images")
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: page.canImage
            wrapMode: Text.Wrap
            opacity: 0.75
            textFormat: Text.PlainText
            text: qsTr("Build this system (%1) as an image: a live or installer ISO, or a disk for a VM or a cloud. Building can take a while. Progress shows in the Console.").arg(page.shownHost)
        }

        InlineMessage {
            Layout.fillWidth: true
            visible: page.canImage && page.imagesModel.error.length > 0
            type: Kirigami.MessageType.Warning
            text: Helpers.richText(page.imagesModel.error)
        }

        Controls.Label {
            objectName: "noFormats"
            Layout.fillWidth: true
            visible: page.canImage && page.system.target_ready && !page.imagesModel.loading && page.imagesModel.error.length === 0 && page.formats.length === 0
            wrapMode: Text.Wrap
            text: qsTr("No image of this system is known to start.")
        }

        RowLayout {
            visible: page.canImage
            spacing: Kirigami.Units.smallSpacing

            FilterPicker {
                options: page.hostList.map(host => ({
                            value: host.name,
                            label: host.name === page.system.host ? qsTr("%1 (selected system)").arg(host.name) : host.name
                        }))
                currentValue: page.shownHost
                purpose: qsTr("System")
                filterPlaceholder: qsTr("Filter systems")
                visible: page.hostList.length > 1

                onPicked: value => {
                    page.imageHost = value === page.system.host ? "" : value;
                    page.imagesModel.load_formats(page.imageHost);
                }
            }

            FilterPicker {
                options: page.formats.map(name => ({
                            value: name,
                            label: page.labels[name] ? qsTr("%1 (%2)").arg(page.labels[name]).arg(name) : name
                        }))
                currentValue: page.format
                purpose: qsTr("Image format")
                filterPlaceholder: qsTr("Filter formats")
                enabled: page.formats.length > 0

                onPicked: value => page.format = value
            }

            LabelButton {
                text: qsTr("Build Image")
                icon.name: "run-build"
                highlighted: true
                enabled: page.formats.indexOf(page.format) >= 0 && !page.system.running

                onClicked: {
                    page.system.build_image(page.imageHost, page.format);
                    page.app.showSection("log");
                }
            }

            Controls.BusyIndicator {
                Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
                Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
                visible: page.imagesModel.loading
                running: visible
            }
        }

        InlineMessage {
            objectName: "imageFailed"
            Layout.fillWidth: true
            visible: page.canImage && page.imagesModel.failed && !page.system.running
            type: Kirigami.MessageType.Error
            text: Helpers.richText(Helpers.fill(qsTr("The %1 image of %2 was not built. The Console says why."), page.lastFormat, page.imagesModel.host))

            actions: [
                Kirigami.Action {
                    text: qsTr("Show Console")
                    icon.name: "dialog-scripts"

                    onTriggered: page.app.showSection("log")
                }
            ]
        }

        InlineMessage {
            objectName: "imageReady"
            Layout.fillWidth: true
            visible: page.canImage && page.imagesModel.file.length > 0
            type: Kirigami.MessageType.Positive
            text: Helpers.richText(Helpers.fill(qsTr("%1 image of %2 ready: %3"), page.lastFormat, page.imagesModel.host, page.imagesModel.file))

            actions: [
                Kirigami.Action {
                    text: qsTr("Save As…")
                    icon.name: "document-save-as"
                    enabled: !page.imagesModel.saving

                    onTriggered: saveDialog.open()
                },
                Kirigami.Action {
                    text: qsTr("Show in Folder")
                    icon.name: "document-open-folder"

                    onTriggered: page.imagesModel.show()
                },
                Kirigami.Action {
                    text: qsTr("Start in VM")
                    icon.name: "media-playback-start"
                    visible: page.startable
                    tooltip: qsTr("Boot it in QEMU. The image itself is not changed")

                    onTriggered: page.imagesModel.start()
                }
            ]
        }

        InlineMessage {
            objectName: "imageNotStarted"
            Layout.fillWidth: true
            visible: page.canImage && page.imagesModel.not_started
            type: Kirigami.MessageType.Error
            text: qsTr("The VM with the image did not start. The Console says why.")

            actions: [
                Kirigami.Action {
                    text: qsTr("Show Console")
                    icon.name: "dialog-scripts"

                    onTriggered: page.app.showSection("log")
                }
            ]
        }

        VmSection {
            id: vmSection

            Layout.fillWidth: true
            visible: page.canImage
            hosts: page.hostList.map(host => host.name)
            ownHost: page.system.host
            busy: page.system.running

            onStartRequested: host => {
                page.system.start_vm(host);
                page.app.showSection("log");
            }
        }
    }

    PortalPicker {
        id: saveDialog

        setupModel: page.app.setupModel
        purpose: "actions-image"
        folder: false
        title: qsTr("Save the Image")
        suggestedName: page.imagesModel.file.split("/").pop() || "image"
        nameFilters: [qsTr("All files (*)")]
        defaultSuffix: ""

        onPicked: path => page.imagesModel.save(path)
    }
}
