pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

// Key files stay unread. nixos-anywhere gets their paths, and only the hardware path is saved.
GridLayout {
    id: form

    required property var setupModel
    property var value: ({})
    property bool hardware: false
    property string flake: ""
    property string node: ""
    property real labelWidth: 0
    readonly property real labelColumnWidth: Math.max(form.labelWidth, form.ownLabelWidth)
    readonly property real ownLabelWidth: Math.max(hardwareLabel.implicitWidth, extraLabel.implicitWidth, kexecLabel.implicitWidth, keysLabel.implicitWidth, sshLabel.implicitWidth, nixLabel.implicitWidth)
    readonly property var diskKeys: form.value.disk_keys || []
    readonly property var sshOptions: form.value.ssh_options || []
    readonly property var nixOptions: form.value.nix_options || []
    // The disk key row whose local file the picker fills.
    property int keyRow: -1

    signal edited

    function set(key: string, changed: var): void {
        const next = Object.assign({}, form.value);
        next[key] = changed;
        form.value = next;
        form.edited();
    }

    function setRow(key: string, index: int, field: string, text: string): void {
        const rows = (form.value[key] || []).map(row => typeof row === "object" ? Object.assign({}, row) : row);
        if (field.length > 0)
            rows[index][field] = text;
        else
            rows[index] = text;
        form.set(key, rows);
    }

    function addRow(key: string, row: var): void {
        form.set(key, (form.value[key] || []).concat([row]));
    }

    function removeRow(key: string, index: int): void {
        form.set(key, (form.value[key] || []).filter((row, at) => at !== index));
    }

    // A row the user added but left empty is not an option yet.
    function sent(): var {
        const next = Object.assign({}, form.value);
        next.disk_keys = form.diskKeys.filter(row => row.remote.length > 0 || row.local.length > 0);
        next.ssh_options = form.sshOptions.filter(text => text.length > 0);
        next.nix_options = form.nixOptions.filter(row => row.name.length > 0 || row.value.length > 0);
        if (!form.hardware)
            next.hardware_path = "";
        return next;
    }

    columns: 2
    columnSpacing: Kirigami.Units.largeSpacing
    rowSpacing: Kirigami.Units.smallSpacing

    FieldLabel {
        id: hardwareLabel

        visible: form.hardware
        Layout.minimumWidth: form.labelColumnWidth
        text: qsTr("Write hardware config to:")
    }

    PathField {
        objectName: "bootstrapHardwarePath"
        visible: form.hardware
        text: form.value.hardware_path || ""
        placeholderText: qsTr("A file inside the flake folder")
        label: hardwareLabel.text

        onTextEdited: text => form.set("hardware_path", text)
        onChooseRequested: hardwarePicker.open()
    }

    FieldLabel {
        id: extraLabel

        Layout.minimumWidth: form.labelColumnWidth
        text: qsTr("Extra files:")
    }

    PathField {
        objectName: "bootstrapExtraFiles"
        text: form.value.extra_files || ""
        placeholderText: qsTr("A folder copied to / of the new system")
        label: extraLabel.text

        onTextEdited: text => form.set("extra_files", text)
        onChooseRequested: extraPicker.open()
    }

    FieldLabel {
        id: kexecLabel

        Layout.minimumWidth: form.labelColumnWidth
        text: qsTr("kexec image:")
    }

    PathField {
        objectName: "bootstrapKexec"
        text: form.value.kexec || ""
        placeholderText: qsTr("The default installer image")
        label: kexecLabel.text

        onTextEdited: text => form.set("kexec", text)
        onChooseRequested: kexecPicker.open()
    }

    FieldLabel {
        id: keysLabel

        Layout.alignment: Qt.AlignTop
        Layout.minimumWidth: form.labelColumnWidth
        text: qsTr("Disk encryption keys:")
    }

    ColumnLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        Repeater {
            // The count, so typing in a row does not rebuild the rows and drop the focus.
            model: form.diskKeys.length

            delegate: RowLayout {
                id: keyRow

                required property int index

                spacing: Kirigami.Units.smallSpacing

                Controls.TextField {
                    id: remoteField

                    objectName: "bootstrapKeyRemote_" + keyRow.index
                    Layout.preferredWidth: Kirigami.Units.gridUnit * 10
                    text: form.diskKeys[keyRow.index]?.remote ?? ""
                    placeholderText: qsTr("path on the node")
                    Accessible.name: qsTr("Key path on the node")

                    onTextEdited: form.setRow("disk_keys", keyRow.index, "remote", remoteField.text)
                }

                PathField {
                    objectName: "bootstrapKeyLocal_" + keyRow.index
                    text: form.diskKeys[keyRow.index]?.local ?? ""
                    placeholderText: qsTr("key file here")
                    label: qsTr("Key file on this machine")

                    onTextEdited: text => form.setRow("disk_keys", keyRow.index, "local", text)
                    onChooseRequested: {
                        form.keyRow = keyRow.index;
                        keyPicker.open();
                    }
                }

                IconButton {
                    text: qsTr("Remove this key")
                    icon.name: "list-remove"

                    onClicked: form.removeRow("disk_keys", keyRow.index)
                }
            }
        }

        LabelButton {
            objectName: "bootstrapKeyAdd"
            text: qsTr("Add Key")
            icon.name: "list-add"

            onClicked: form.addRow("disk_keys", {
                remote: "",
                local: ""
            })
        }
    }

    FieldLabel {
        id: sshLabel

        Layout.alignment: Qt.AlignTop
        Layout.minimumWidth: form.labelColumnWidth
        text: qsTr("SSH options:")
    }

    ColumnLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        Repeater {
            model: form.sshOptions.length

            delegate: RowLayout {
                id: sshRow

                required property int index

                spacing: Kirigami.Units.smallSpacing

                Controls.TextField {
                    id: sshField

                    objectName: "bootstrapSsh_" + sshRow.index
                    Layout.fillWidth: true
                    text: form.sshOptions[sshRow.index] ?? ""
                    placeholderText: qsTr("Name=value, such as ConnectTimeout=10")
                    Accessible.name: qsTr("SSH option")

                    onTextEdited: form.setRow("ssh_options", sshRow.index, "", sshField.text)
                }

                IconButton {
                    text: qsTr("Remove this SSH option")
                    icon.name: "list-remove"

                    onClicked: form.removeRow("ssh_options", sshRow.index)
                }
            }
        }

        LabelButton {
            objectName: "bootstrapSshAdd"
            text: qsTr("Add SSH Option")
            icon.name: "list-add"

            onClicked: form.addRow("ssh_options", "")
        }
    }

    FieldLabel {
        id: nixLabel

        Layout.alignment: Qt.AlignTop
        Layout.minimumWidth: form.labelColumnWidth
        text: qsTr("Nix options:")
    }

    NixOptionRows {
        prefix: "bootstrapNix"
        Layout.fillWidth: true
        rows: form.nixOptions

        onEdited: rows => form.set("nix_options", rows)
    }

    PortalPicker {
        id: hardwarePicker

        setupModel: form.setupModel
        purpose: "bootstrap-hardware"
        folder: false
        title: qsTr("Choose Where nixos-anywhere Writes the Hardware Config of %1").arg(form.node)
        suggestedName: "facter.json"
        nameFilters: [qsTr("All files (*)")]
        defaultSuffix: ""
        startFolder: form.flake

        onPicked: path => form.set("hardware_path", path)
    }

    PortalPicker {
        id: extraPicker

        setupModel: form.setupModel
        purpose: "bootstrap-extra-files"
        title: qsTr("Choose the folder copied to the new system")
        startFolder: form.flake

        onPicked: path => form.set("extra_files", path)
    }

    PortalPicker {
        id: kexecPicker

        setupModel: form.setupModel
        purpose: "bootstrap-kexec"
        folder: false
        existing: true
        title: qsTr("Choose the kexec Installer Image")
        nameFilters: [qsTr("All files (*)")]

        onPicked: path => form.set("kexec", path)
    }

    PortalPicker {
        id: keyPicker

        setupModel: form.setupModel
        purpose: "bootstrap-disk-key"
        folder: false
        existing: true
        title: qsTr("Choose a Disk Encryption Key File")
        nameFilters: [qsTr("All files (*)")]

        onPicked: path => {
            if (form.keyRow >= 0 && form.keyRow < form.diskKeys.length)
                form.setRow("disk_keys", form.keyRow, "local", path);
        }
    }
}
