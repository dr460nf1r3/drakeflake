pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/kinds.js" as Kinds
import "../../main/recipes.js" as Recipes
import "facts.js" as Facts
import "findings.js" as Findings
import "hardware.js" as Hardware

ColumnLayout {
    id: check

    required property var app
    required property bool severalSystems
    readonly property var hardware: check.app.hardwareModel
    readonly property var options: check.app.optionModel
    readonly property var changes: check.app.changeModel
    readonly property var facts: check.hardware.facts
    readonly property var signs: check.hardware.signs
    readonly property var fine: check.shownChecks.filter(item => item.state === "fine").map(item => Hardware.describe(item.key).fine)
    readonly property string nvidiaRecipe: "nvidia"
    readonly property bool hasNvidiaRecipe: Recipes.usable(check.app).some(recipe => recipe.id === check.nvidiaRecipe)
    property string stageError: ""

    // Replaced only when they change, or the buttons are destroyed while they are in use.
    property var shownChecks: []
    readonly property var checks: {
        void check.options.revision;
        void check.changes.revision;

        if (!check.options.values_ready)
            return [];

        const touched = check.options.hardware_options(check.signs).filter(name => check.changes.option_state(name) !== "");
        return check.options.hardware_checks(check.signs, touched);
    }

    function requestValues(): void {
        if (!check.options.values_ready)
            return;

        for (const name of check.options.hardware_options(check.signs)) {
            if (check.options.details(name).valueState === Kinds.valueUnknown)
                check.options.request_value(name);
        }
    }

    function stage(item: var): void {
        const type = check.options.details(item.option).type;
        check.stageError = check.changes.stage_setting(item.option, type, item.input, {
            mode: item.mode,
            host: check.changes.host_scope_allowed(item.option) ? check.app.systemModel.host : ""
        });

        if (check.stageError.length === 0)
            check.app.showSection("changes");
    }

    function openNvidiaHelp(): void {
        if (check.hasNvidiaRecipe)
            Recipes.show(check.app, check.nvidiaRecipe);
        else
            check.app.showDoc("maintenance.md", "nvidia-graphics");
    }

    visible: check.facts !== null
    spacing: Kirigami.Units.largeSpacing

    onChecksChanged: {
        if (JSON.stringify(check.checks) !== JSON.stringify(check.shownChecks))
            check.shownChecks = check.checks;
    }
    onSignsChanged: check.requestValues()
    Component.onCompleted: {
        check.shownChecks = check.checks;
        check.requestValues();
    }

    Connections {
        function onState_changed(): void {
            check.requestValues();
        }

        target: check.options
    }

    SectionHeading {
        text: qsTr("Your Hardware")
    }

    Controls.Label {
        objectName: "hardwareIntro"
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        opacity: 0.75
        text: check.facts?.virtual ? qsTr("This is a virtual machine. Its host takes care of microcode, firmware and power, so nothing is proposed for them.") : qsTr("The settings that your configuration misses for this computer. What is read here stays on this computer.")
    }

    GridLayout {
        Layout.fillWidth: true
        columns: 2
        columnSpacing: Kirigami.Units.largeSpacing
        rowSpacing: 0

        Repeater {
            model: check.facts ? [].concat(...Facts.rows(check.facts).map(row => [row.label, row.value])) : []

            delegate: Controls.Label {
                required property int index
                required property string modelData
                readonly property bool isValue: index % 2 === 1

                objectName: isValue ? "hardwareFact" : ""
                Layout.fillWidth: isValue
                Layout.alignment: Qt.AlignTop
                opacity: isValue ? 1 : 0.75
                wrapMode: isValue ? Text.Wrap : Text.NoWrap
                textFormat: Text.PlainText
                text: modelData
            }
        }
    }

    RowLayout {
        objectName: "hardwareLoading"
        visible: check.hardware.loading
        spacing: Kirigami.Units.smallSpacing

        Controls.BusyIndicator {
            Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
            Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
            running: check.hardware.loading
        }

        Controls.Label {
            Layout.fillWidth: true
            opacity: 0.75
            wrapMode: Text.Wrap
            text: qsTr("Comparing it with your configuration…")
        }
    }

    ErrorMessage {
        objectName: "compareError"
        Layout.fillWidth: true
        problem: check.hardware.error
    }

    ErrorMessage {
        objectName: "stageError"
        Layout.fillWidth: true
        problem: check.stageError
    }

    HardwareTips {
        Layout.fillWidth: true
        pins: check.app.pinsModel
        severalSystems: check.severalSystems

        onStageRequested: name => {
            check.app.pinsModel.use_module(name);
            check.app.showSection("changes");
        }
    }

    Repeater {
        model: check.shownChecks.filter(item => item.state !== "fine")

        delegate: SuggestionCard {
            id: proposal

            required property var modelData
            readonly property bool isGuide: proposal.modelData.state === "guide"

            objectName: "proposal-" + proposal.modelData.key
            Layout.fillWidth: true
            title: Hardware.describe(proposal.modelData.key).title
            description: Hardware.describe(proposal.modelData.key).text
            code: proposal.modelData.option ?? ""
            button.objectName: "followProposal"
            button.text: !proposal.isGuide ? qsTr("Stage") : check.hasNvidiaRecipe ? qsTr("Open the Recipe") : qsTr("Open the Guide")
            button.icon.name: proposal.isGuide ? "go-next" : "list-add"

            onFollowed: proposal.isGuide ? check.openNvidiaHelp() : check.stage(proposal.modelData)
        }
    }

    Repeater {
        model: check.hardware.findings

        delegate: SuggestionCard {
            id: finding

            required property var modelData
            readonly property var texts: Findings.describe(finding.modelData)

            objectName: "finding-" + finding.modelData.key
            Layout.fillWidth: true
            title: finding.texts.title
            description: finding.texts.text
            code: finding.texts.code ?? ""
            symbol: "data-warning"
            symbolColor: Kirigami.Theme.neutralTextColor
        }
    }

    Controls.Label {
        objectName: "hardwareFine"
        Layout.fillWidth: true
        visible: check.fine.length > 0
        wrapMode: Text.Wrap
        opacity: 0.75
        text: qsTr("Already set up: %1.").arg(check.fine.join(", "))
    }
}
