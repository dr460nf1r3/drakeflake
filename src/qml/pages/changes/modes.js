.pragma library

function offered(can) {
    return [
        {
            value: "switch",
            label: qsTr("Switch now"),
            button: qsTr("Apply"),
            icon: "dialog-ok-apply",
            hint: qsTr("Write the files, build and switch to the new configuration")
        },
        {
            value: "guard",
            label: qsTr("Switch with a safety timer"),
            button: qsTr("Apply"),
            icon: "chronometer",
            hint: qsTr("Switch, and go back unless you confirm within two minutes")
        },
        {
            value: "test",
            label: qsTr("Until reboot"),
            button: qsTr("Apply"),
            icon: "media-playback-start",
            hint: qsTr("Switch now, and start the earlier system again on the next boot")
        },
        {
            value: "boot",
            label: qsTr("On next boot"),
            button: qsTr("Apply"),
            icon: "system-reboot",
            hint: qsTr("Build now and leave the running system as it is until you restart")
        },
        {
            value: "build",
            label: qsTr("Test build only"),
            button: qsTr("Save and Build"),
            icon: "run-build",
            hint: qsTr("Write the files and build without activating anything")
        },
        {
            value: "vm",
            label: qsTr("Try in a VM"),
            button: qsTr("Save and Start VM"),
            icon: "computer",
            hint: qsTr("Write the files and start the system in a virtual machine with an empty disk")
        },
        {
            value: "save",
            label: qsTr("Save only"),
            button: qsTr("Save"),
            icon: "document-save",
            hint: qsTr("Write the files without building")
        }
    ].filter(mode => can.apply.includes(mode.value));
}
