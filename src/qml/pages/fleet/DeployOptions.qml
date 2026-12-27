pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "goals.js" as Goals

ColumnLayout {
    id: form

    required property var fleet
    // Set once by the owner. Edits replace it here, and the owner reads `sent()` after `edited`.
    property var value: ({})
    property real labelWidth: 0
    // The nodes to pick the first wave from. The defaults in Settings belong to no hive, so they have none.
    property var nodeNames: []
    // An owner may pass a wider column to line up with its other fields, never a narrower one.
    readonly property real labelColumnWidth: Math.max(form.labelWidth, goalLabel.implicitWidth, parallelLabel.implicitWidth, evalLabel.implicitWidth, copyLabel.implicitWidth, waveLabel.implicitWidth, form.nodeNames.length > 1 ? firstLabel.implicitWidth : 0, buildLabel.implicitWidth, evaluatorLabel.implicitWidth, optionsLabel.implicitWidth, nixLabel.implicitWidth)
    readonly property bool keysOnly: form.fleet.deploy_rules(form.value, {}).keys_only === true
    readonly property var nixOptions: form.value.nix_options || []
    readonly property var usualFlags: [
        {
            key: "upload_keys",
            text: qsTr("Upload keys"),
            fallback: true
        },
        {
            key: "reboot",
            text: qsTr("Reboot after the deploy"),
            fallback: false
        },
        {
            key: "safety_timer",
            text: qsTr("Safety timer"),
            fallback: false
        }
    ]
    readonly property var rareFlags: [
        {
            key: "substitute",
            text: qsTr("Use substitutes on the node"),
            fallback: true
        },
        {
            key: "gzip",
            text: qsTr("Compress the copy"),
            fallback: true
        },
        {
            key: "keep_result",
            text: qsTr("Keep the build result"),
            fallback: false
        },
        {
            key: "force_replace_unknown_profiles",
            text: qsTr("Replace unknown profiles"),
            fallback: false
        },
        {
            key: "show_trace",
            text: qsTr("Show trace"),
            fallback: false
        },
        {
            key: "impure",
            text: qsTr("Impure evaluation"),
            fallback: false
        }
    ]
    property bool rareShown: false
    // A folded option that differs from what colmena does must not go unseen.
    readonly property int rareChanged: [(form.value.parallel ?? 10) !== 10, (form.value.eval_node_limit ?? 0) !== 0, (form.value.wave_size ?? 0) !== 0, (form.value.canary || []).length > 0, (form.value.build_on_target || "hive") !== "hive", (form.value.evaluator || "chunked") !== "chunked", form.nixOptions.length > 0].concat(form.rareFlags.map(flag => (form.value[flag.key] ?? flag.fallback) !== flag.fallback)).filter(Boolean).length

    signal edited

    function set(key: string, changed: var): void {
        form.value = Object.assign({}, form.value, Goals.withChoice(form.fleet, form.value, key, changed));
        form.edited();
    }

    // A row the user added but left empty is not an option yet.
    function sent(): var {
        const next = Object.assign({}, form.value);
        next.nix_options = form.nixOptions.filter(row => row.name.length > 0 || row.value.length > 0);
        return next;
    }

    spacing: Kirigami.Units.smallSpacing

    GridLayout {
        Layout.fillWidth: true
        columns: 2
        columnSpacing: Kirigami.Units.largeSpacing
        rowSpacing: Kirigami.Units.smallSpacing

        FieldLabel {
            id: goalLabel

            Layout.minimumWidth: form.labelColumnWidth
            text: qsTr("Goal:")
        }

        FilterPicker {
            objectName: "deployGoal"
            Layout.minimumWidth: Kirigami.Units.gridUnit * 14
            options: Goals.goals()
            currentValue: form.value.goal || "switch"
            purpose: goalLabel.text

            onPicked: chosen => form.set("goal", chosen)
        }

        FieldLabel {
            id: optionsLabel

            Layout.minimumWidth: form.labelColumnWidth
            text: qsTr("Options:")
        }

        Flags {
            Layout.fillWidth: true
            entries: form.usualFlags
        }
    }

    LabelButton {
        objectName: "deployMore"
        text: {
            if (form.rareShown)
                return qsTr("Fewer Options");
            return form.rareChanged > 0 ? qsTr("More Options (%1 Changed)").arg(form.rareChanged) : qsTr("More Options");
        }
        icon.name: form.rareShown ? "go-up" : "go-down"

        onClicked: form.rareShown = !form.rareShown
    }

    GridLayout {
        objectName: "deployRare"
        Layout.fillWidth: true
        visible: form.rareShown
        columns: 2
        columnSpacing: Kirigami.Units.largeSpacing
        rowSpacing: Kirigami.Units.smallSpacing

        FieldLabel {
            id: parallelLabel

            Layout.minimumWidth: form.labelColumnWidth
            text: qsTr("Nodes at once:")
        }

        Controls.SpinBox {
            id: parallelBox

            objectName: "deployParallel"
            from: 0
            to: 999
            value: form.value.parallel ?? 10
            editable: true
            textFromValue: (count, locale) => count === 0 ? qsTr("no limit") : String(count)
            valueFromText: (text, locale) => {
                const digits = text.match(/\d+/);
                return digits ? parseInt(digits[0], 10) : 0;
            }
            Accessible.name: qsTr("Nodes deployed at once")

            onValueModified: form.set("parallel", parallelBox.value)
        }

        FieldLabel {
            id: evalLabel

            Layout.minimumWidth: form.labelColumnWidth
            text: qsTr("Evaluate at once:")
        }

        Controls.SpinBox {
            id: evalBox

            objectName: "deployEvalLimit"
            from: 0
            to: 999
            value: form.value.eval_node_limit ?? 0
            editable: true
            textFromValue: (count, locale) => count === 0 ? qsTr("automatic") : String(count)
            valueFromText: (text, locale) => {
                const digits = text.match(/\d+/);
                return digits ? parseInt(digits[0], 10) : 0;
            }
            Accessible.name: qsTr("Nodes evaluated at once")

            onValueModified: form.set("eval_node_limit", evalBox.value)
        }

        FieldLabel {
            id: waveLabel

            Layout.minimumWidth: form.labelColumnWidth
            text: qsTr("Nodes per wave:")
        }

        Controls.SpinBox {
            id: waveBox

            objectName: "deployWaveSize"
            from: 0
            to: 999
            value: form.value.wave_size ?? 0
            editable: true
            textFromValue: (count, locale) => count === 0 ? qsTr("all nodes") : String(count)
            valueFromText: (text, locale) => {
                const digits = text.match(/\d+/);
                return digits ? parseInt(digits[0], 10) : 0;
            }
            Accessible.name: qsTr("Nodes per wave")

            onValueModified: form.set("wave_size", waveBox.value)
        }

        FieldLabel {
            id: firstLabel

            Layout.minimumWidth: form.labelColumnWidth
            visible: form.nodeNames.length > 1
            text: qsTr("Deploy first:")
        }

        Flow {
            Layout.fillWidth: true
            visible: firstLabel.visible
            spacing: Kirigami.Units.largeSpacing

            Repeater {
                model: form.nodeNames

                delegate: CheckBox {
                    id: first

                    required property string modelData

                    objectName: "deployFirst_" + first.modelData
                    text: first.modelData
                    checked: (form.value.canary || []).includes(first.modelData)

                    onToggled: form.set("canary", Goals.withName(form.value.canary || [], first.modelData, first.checked))
                }
            }
        }

        FieldLabel {
            id: buildLabel

            Layout.minimumWidth: form.labelColumnWidth
            text: qsTr("Build on:")
        }

        FilterPicker {
            objectName: "deployBuildOnTarget"
            Layout.minimumWidth: Kirigami.Units.gridUnit * 14
            options: [
                {
                    value: "hive",
                    label: qsTr("As each node sets it")
                },
                {
                    value: "always",
                    label: qsTr("Every node")
                },
                {
                    value: "never",
                    label: qsTr("This machine")
                }
            ]
            currentValue: form.value.build_on_target || "hive"
            purpose: buildLabel.text

            onPicked: chosen => form.set("build_on_target", chosen)
        }

        FieldLabel {
            id: evaluatorLabel

            Layout.minimumWidth: form.labelColumnWidth
            text: qsTr("Evaluation:")
        }

        FilterPicker {
            objectName: "deployEvaluator"
            Layout.minimumWidth: Kirigami.Units.gridUnit * 14
            options: [
                {
                    value: "chunked",
                    label: qsTr("In chunks")
                },
                {
                    value: "streaming",
                    label: qsTr("Streaming")
                }
            ]
            currentValue: form.value.evaluator || "chunked"
            purpose: evaluatorLabel.text

            onPicked: chosen => form.set("evaluator", chosen)
        }

        FieldLabel {
            id: copyLabel

            Layout.minimumWidth: form.labelColumnWidth
            text: qsTr("Build and copy:")
        }

        Flags {
            Layout.fillWidth: true
            entries: form.rareFlags
        }

        FieldLabel {
            id: nixLabel

            Layout.minimumWidth: form.labelColumnWidth
            text: qsTr("Nix options:")
        }

        NixOptionRows {
            prefix: "deployNix"
            Layout.fillWidth: true
            rows: form.nixOptions

            onEdited: rows => form.set("nix_options", rows)
        }
    }

    component Flags: Flow {
        id: flags

        required property var entries

        spacing: Kirigami.Units.largeSpacing

        Repeater {
            model: flags.entries

            delegate: CheckBox {
                id: flag

                required property var modelData

                objectName: "deploy_" + flag.modelData.key
                text: flag.modelData.text
                // Keys only always uploads them, and colmena refuses `--no-keys` with it.
                enabled: flag.modelData.key !== "upload_keys" || !form.keysOnly
                checked: form.value[flag.modelData.key] ?? flag.modelData.fallback

                onToggled: form.set(flag.modelData.key, flag.checked)
            }
        }
    }
}
