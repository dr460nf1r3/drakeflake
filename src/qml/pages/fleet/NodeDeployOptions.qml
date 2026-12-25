pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "goals.js" as Goals

// Node names come from the hive, so they are plain text.
ColumnLayout {
    id: list

    required property var fleet
    // One entry per node of the plan: { name, options, changed, own, hive, reboots, keys_only }.
    property var entries: []
    // By node name. Kept here, so an open editor follows its node when the plan reorders the rows.
    property var editing: ({})
    readonly property var gone: ({
            name: "",
            options: {},
            changed: {},
            own: false,
            hive: false,
            reboots: false,
            keys_only: false
        })

    // `options` holds every per-node option the node sets apart from the run-wide ones.
    signal optionsChosen(string name, var options)
    signal resetChosen(string name)

    function setEditing(name: string, open: bool): void {
        const next = Object.assign({}, list.editing);
        next[name] = open;
        list.editing = next;
    }

    spacing: Kirigami.Units.smallSpacing

    Repeater {
        // The count, so a new plan changes the rows in place and the focus stays.
        model: list.entries.length

        delegate: ColumnLayout {
            id: node

            required property int index
            // Removed rows still evaluate once against the shorter list.
            readonly property var entry: list.entries[node.index] || list.gone
            readonly property bool hive: node.entry.hive === true
            readonly property bool editing: list.editing[node.entry.name] === true

            function choose(key: string, value: var): void {
                const next = Object.assign({}, node.entry.changed, Goals.withChoice(list.fleet, node.entry.options, key, value));
                list.optionsChosen(node.entry.name, next);
            }

            objectName: "deployNode_" + node.entry.name
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            RowLayout {
                Layout.fillWidth: true
                spacing: Kirigami.Units.largeSpacing

                Controls.Label {
                    textFormat: Text.PlainText
                    text: node.entry.name
                    font.bold: true
                }

                Tag {
                    objectName: "deployOwn_" + node.entry.name
                    visible: node.entry.own
                    tone: "info"
                    text: qsTr("own options")
                }

                Controls.Label {
                    objectName: "deploySummary_" + node.entry.name
                    Layout.fillWidth: true
                    textFormat: Text.PlainText
                    elide: Text.ElideRight
                    opacity: 0.75
                    text: Goals.summary(node.entry)
                }

                LabelButton {
                    objectName: "deployChange_" + node.entry.name
                    text: node.editing ? qsTr("Done") : qsTr("Change")
                    icon.name: node.editing ? "dialog-ok" : "document-edit"
                    Accessible.name: node.editing ? qsTr("Done changing %1").arg(node.entry.name) : qsTr("Change the options of %1").arg(node.entry.name)

                    onClicked: list.setEditing(node.entry.name, !node.editing)
                }

                LabelButton {
                    objectName: "deployReset_" + node.entry.name
                    visible: node.entry.own
                    text: qsTr("Reset")
                    icon.name: "edit-undo"
                    Accessible.name: qsTr("Reset %1 to the options above").arg(node.entry.name)

                    onClicked: list.resetChosen(node.entry.name)
                }
            }

            GridLayout {
                Layout.fillWidth: true
                Layout.leftMargin: Kirigami.Units.gridUnit
                visible: node.editing
                columns: 2
                columnSpacing: Kirigami.Units.largeSpacing
                rowSpacing: Kirigami.Units.smallSpacing

                FieldLabel {
                    text: qsTr("Goal:")
                }

                FilterPicker {
                    objectName: "deployGoal_" + node.entry.name
                    Layout.minimumWidth: Kirigami.Units.gridUnit * 14
                    options: Goals.goals()
                    currentValue: node.entry.options.goal
                    purpose: qsTr("Goal of %1").arg(node.entry.name)

                    onPicked: chosen => node.choose("goal", chosen)
                }

                FieldLabel {
                    text: qsTr("Build on:")
                }

                FilterPicker {
                    objectName: "deployBuildOn_" + node.entry.name
                    Layout.minimumWidth: Kirigami.Units.gridUnit * 14
                    options: Goals.places(node.hive)
                    enabled: !node.entry.keys_only
                    currentValue: node.entry.options.build_on_target
                    purpose: qsTr("Build %1 on").arg(node.entry.name)

                    onPicked: chosen => node.choose("build_on_target", chosen)
                }

                FieldLabel {
                    text: qsTr("Options:")
                }

                Flow {
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.largeSpacing

                    Repeater {
                        model: Goals.nodeFlags()

                        delegate: Controls.CheckBox {
                            id: flag

                            required property var modelData

                            objectName: "deploy_" + flag.modelData.key + "_" + node.entry.name
                            text: flag.modelData.text
                            enabled: !node.entry.keys_only
                            checked: node.entry.options[flag.modelData.key] === true

                            onToggled: node.choose(flag.modelData.key, flag.checked)
                        }
                    }
                }
            }
        }
    }
}
