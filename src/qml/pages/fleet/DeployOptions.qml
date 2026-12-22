pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "goals.js" as Goals

GridLayout {
    id: form

    // Set once by the owner. Edits replace it here, and the owner reads `sent()` after `edited`.
    property var value: ({})
    property real labelWidth: 0
    // An owner may pass a wider column to line up with its other fields, never a narrower one.
    readonly property real labelColumnWidth: Math.max(form.labelWidth, goalLabel.implicitWidth, parallelLabel.implicitWidth, buildLabel.implicitWidth, optionsLabel.implicitWidth, nixLabel.implicitWidth)
    readonly property var nixOptions: form.value.nix_options || []

    signal edited

    function set(key: string, changed: var): void {
        form.value = Object.assign({}, form.value, Goals.withChoice(form.value, key, changed));
        form.edited();
    }

    // A row the user added but left empty is not an option yet.
    function sent(): var {
        const next = Object.assign({}, form.value);
        next.nix_options = form.nixOptions.filter(row => row.name.length > 0 || row.value.length > 0);
        return next;
    }

    columns: 2
    columnSpacing: Kirigami.Units.largeSpacing
    rowSpacing: Kirigami.Units.smallSpacing

    FieldLabel {
        id: goalLabel

        Layout.minimumWidth: form.labelColumnWidth
        text: qsTr("Goal:")
    }

    ValueComboBox {
        objectName: "deployGoal"
        Layout.minimumWidth: Kirigami.Units.gridUnit * 14
        model: Goals.goals()
        value: form.value.goal || "switch"
        Accessible.name: goalLabel.text

        onChosen: chosen => form.set("goal", chosen)
    }

    FieldLabel {
        id: parallelLabel

        Layout.minimumWidth: form.labelColumnWidth
        text: qsTr("Nodes at once:")
    }

    RowLayout {
        spacing: Kirigami.Units.largeSpacing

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
    }

    FieldLabel {
        id: buildLabel

        Layout.minimumWidth: form.labelColumnWidth
        text: qsTr("Build on:")
    }

    RowLayout {
        spacing: Kirigami.Units.largeSpacing

        ValueComboBox {
            objectName: "deployBuildOnTarget"
            Layout.minimumWidth: Kirigami.Units.gridUnit * 14
            model: [
                {
                    value: "hive",
                    text: qsTr("As each node sets it")
                },
                {
                    value: "always",
                    text: qsTr("Every node")
                },
                {
                    value: "never",
                    text: qsTr("This machine")
                }
            ]
            value: form.value.build_on_target || "hive"
            Accessible.name: buildLabel.text

            onChosen: chosen => form.set("build_on_target", chosen)
        }

        ValueComboBox {
            objectName: "deployEvaluator"
            model: [
                {
                    value: "chunked",
                    text: qsTr("Evaluate in chunks")
                },
                {
                    value: "streaming",
                    text: qsTr("Evaluate streaming")
                }
            ]
            value: form.value.evaluator || "chunked"
            Accessible.name: qsTr("Evaluator")

            onChosen: chosen => form.set("evaluator", chosen)
        }
    }

    FieldLabel {
        id: optionsLabel

        Layout.minimumWidth: form.labelColumnWidth
        text: qsTr("Options:")
    }

    Flow {
        Layout.fillWidth: true
        spacing: Kirigami.Units.largeSpacing

        Repeater {
            model: [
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

            delegate: Controls.CheckBox {
                id: flag

                required property var modelData

                objectName: "deploy_" + flag.modelData.key
                text: flag.modelData.text
                // Keys only always uploads them, and colmena refuses `--no-keys` with it.
                enabled: flag.modelData.key !== "upload_keys" || !Goals.keysOnly(form.value.goal)
                checked: form.value[flag.modelData.key] ?? flag.modelData.fallback

                onToggled: form.set(flag.modelData.key, flag.checked)
            }
        }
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
