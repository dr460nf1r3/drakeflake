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
    readonly property string cpu: page.app.pinsModel.hardware ? page.app.pinsModel.hardware.cpu : ""
    readonly property bool targetReady: page.system.target_ready
    readonly property string target: page.system.flake + "#" + page.system.host
    property string imageHost: ""
    readonly property string shownHost: page.imageHost.length > 0 ? page.imageHost : page.system.host
    readonly property var hostList: page.system.hosts.filter(host => host.kind === "nixos")
    readonly property bool startable: Formats.startable(page.imagesModel.format)

    // Replaced only when they change: rebuilding mid-use destroys the buttons and Breeze logs "Value is null".
    property var shownRecommendations: []
    property string followError: ""
    readonly property var recommendations: {
        void page.app.optionModel.revision;
        void page.app.changeModel.revision;

        if (!page.app.optionModel.values_ready)
            return [];

        const generations = page.system.capabilities.generations ? page.generationsModel.generations.length : 0;
        const touched = page.app.optionModel.recommendation_options(page.cpu).filter(name => page.app.changeModel.option_state(name) !== "");
        return page.app.optionModel.recommendations(page.cpu, generations, page.nixpkgsDays(), touched);
    }

    function nixpkgsDays(): int {
        const nixpkgs = page.inputsModel.inputs.find(input => input.name === "nixpkgs");
        return nixpkgs?.last_modified ? Helpers.ageInDays(nixpkgs.last_modified) : 0;
    }

    function loadFormats(): void {
        if (page.targetReady && page.canImage && page.formats.length === 0 && !page.imagesModel.loading)
            page.imagesModel.load_formats(page.imageHost);
    }

    function requestValues(): void {
        if (!page.app.optionModel.values_ready)
            return;

        for (const name of page.app.optionModel.recommendation_options(page.cpu)) {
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

            if (errors.length === 0)
                page.app.showSection("changes");
            else
                page.followError = errors.join("\n");
        } else if (item.search) {
            page.app.optionQuery = item.search;
            page.app.showOption(item.search);
        } else if (item.section) {
            page.app.showSection(item.section);
        }
    }

    title: qsTr("Actions")

    onRecommendationsChanged: {
        if (JSON.stringify(page.recommendations) !== JSON.stringify(page.shownRecommendations))
            page.shownRecommendations = page.recommendations;
    }
    onCpuChanged: page.requestValues()
    onTargetChanged: {
        page.imageHost = "";
        vmSection.picked = "";
    }
    // Later, since the drop of the old target can still wait in the mailbox of the model.
    onTargetReadyChanged: {
        if (page.targetReady && page.visible)
            Qt.callLater(page.loadFormats);
    }
    onVisibleChanged: {
        if (page.visible)
            page.loadFormats();
    }
    Component.onCompleted: {
        page.shownRecommendations = page.recommendations;
        page.generationsModel.load_generations();
        page.loadFormats();
        page.app.pinsModel.load_hardware();
        page.requestValues();

        if (page.inputsModel.inputs.length === 0)
            page.inputsModel.load(false);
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
            visible: page.canImage
            text: qsTr("Create Images")
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: page.canImage
            wrapMode: Text.Wrap
            opacity: 0.75
            textFormat: Text.PlainText
            text: qsTr("Build this system (%1) as an image: a live or installer ISO, a VM disk, an SD card image, a container or a cloud image. Building can take a while. Progress shows in the Console.").arg(page.shownHost)
        }

        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.canImage && page.imagesModel.error.length > 0
            type: Kirigami.MessageType.Warning
            text: Helpers.richText(page.imagesModel.error)
        }

        RowLayout {
            visible: page.canImage
            spacing: Kirigami.Units.smallSpacing

            FilterPicker {
                options: page.hostList.map(host => ({
                            value: host.name,
                            label: host.name === page.system.host ? qsTr("%1 (this system)").arg(host.name) : host.name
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

        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.canImage && page.imagesModel.file.length > 0
            type: Kirigami.MessageType.Positive
            text: Helpers.richText(qsTr("%1 image ready: %2").arg(page.labels[page.imagesModel.format] || page.imagesModel.format).arg(page.imagesModel.file))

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

        SectionHeading {
            Layout.topMargin: page.canImage ? Kirigami.Units.largeSpacing : 0
            text: qsTr("Recommendations")
        }

        Kirigami.InlineMessage {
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

            delegate: Kirigami.AbstractCard {
                id: suggestion

                required property var modelData
                readonly property var texts: Recommendations.describe(suggestion.modelData)

                Layout.fillWidth: true

                contentItem: RowLayout {
                    spacing: Kirigami.Units.largeSpacing

                    Kirigami.Icon {
                        source: "help-hint"
                        isMask: true
                        color: Kirigami.Theme.highlightColor
                        Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
                        Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
                        Layout.alignment: Qt.AlignTop
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 0

                        Controls.Label {
                            Layout.fillWidth: true
                            wrapMode: Text.Wrap
                            textFormat: Text.PlainText
                            font.bold: true
                            text: suggestion.texts.title
                        }

                        Controls.Label {
                            Layout.fillWidth: true
                            wrapMode: Text.Wrap
                            textFormat: Text.PlainText
                            opacity: 0.85
                            text: suggestion.texts.text
                        }
                    }

                    LabelButton {
                        objectName: "followRecommendation"
                        Layout.alignment: Qt.AlignVCenter
                        text: suggestion.modelData.option ? qsTr("Stage") : suggestion.modelData.search ? qsTr("Show Them") : qsTr("Open %1").arg(Sections.title(suggestion.modelData.section))
                        icon.name: suggestion.modelData.option ? "list-add" : "go-next"

                        onClicked: page.follow(suggestion.modelData)
                    }
                }
            }
        }

        HardwareTips {
            Layout.fillWidth: true
            pins: page.app.pinsModel
            severalSystems: page.hostList.length > 1

            onStageRequested: name => {
                page.app.pinsModel.use_module(name);
                page.app.showSection("changes");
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
