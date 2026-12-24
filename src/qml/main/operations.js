.pragma library

function describe(name) {
    switch (name) {
    case "apply":
    case "review-apply":
        return {
            doing: qsTr("Applying changes…"),
            quit: qsTr("Quit while changes are being applied?"),
            effect: qsTr("The build stops. The files stay as they were saved. A switch that already started can leave some services on the old version.")
        };
    case "rebuild":
        return {
            doing: qsTr("Rebuilding the system…"),
            quit: qsTr("Quit while the system is being rebuilt?"),
            effect: qsTr("The build stops. A switch that already started can leave some services on the old version.")
        };
    case "generation":
        return {
            doing: qsTr("Changing the generation…"),
            quit: qsTr("Quit while the generation is being changed?"),
            effect: qsTr("A switch that already started can leave some services on the old version.")
        };
    case "restore":
        return {
            doing: qsTr("Restoring earlier settings…"),
            quit: qsTr("Quit while earlier settings are being restored?"),
            effect: qsTr("The operation stops. Check the Changes page before you apply again.")
        };
    case "cleanup":
        return {
            doing: qsTr("Cleaning up…"),
            quit: qsTr("Quit while the cleanup runs?"),
            effect: qsTr("What was deleted stays deleted, the rest is kept.")
        };
    case "update-lock":
        return {
            doing: qsTr("Updating the inputs…"),
            quit: qsTr("Quit while the inputs are being updated?"),
            effect: qsTr("The update stops.")
        };
    case "fix-flake":
        return {
            doing: qsTr("Changing the files of the flake…"),
            quit: qsTr("Quit while files of the flake are being changed?"),
            effect: qsTr("Nix may not have brought flake.lock in line yet. The next rebuild does.")
        };
    case "image":
        return {
            doing: qsTr("Building the image…"),
            quit: qsTr("Quit while the image is being built?"),
            effect: qsTr("The build stops. The parts that are done are kept, so the next build is shorter.")
        };
    case "vm":
        return {
            doing: qsTr("Running the VM…"),
            quit: qsTr("Quit while the VM runs?"),
            effect: qsTr("The VM is turned off.")
        };
    case "fleet-review":
        return {
            doing: qsTr("Building the nodes for the review…"),
            quit: qsTr("Quit while the nodes are being built?"),
            effect: qsTr("The build stops. No node is changed.")
        };
    case "fleet-deploy":
        return {
            doing: qsTr("Deploying to the fleet…"),
            quit: qsTr("Quit while nodes are being deployed?"),
            effect: qsTr("The deploy stops. A node that is activating can be left half switched.")
        };
    case "fleet-rollback":
        return {
            doing: qsTr("Rolling back a node…"),
            quit: qsTr("Quit while a node is being rolled back?"),
            effect: qsTr("The roll back stops. The node can be left half switched.")
        };
    case "fleet-bootstrap":
        return {
            doing: qsTr("Installing NixOS on a node…"),
            quit: qsTr("Quit while NixOS is being installed?"),
            effect: qsTr("The installation stops. The disks of the node can already be erased, so it may not start again.")
        };
    default:
        return {
            doing: qsTr("Working…"),
            quit: qsTr("Quit while an operation runs?"),
            effect: qsTr("The operation stops where it is.")
        };
    }
}
