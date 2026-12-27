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
    case "save":
        return {
            doing: qsTr("Saving changes…"),
            quit: qsTr("Quit while changes are being saved?"),
            effect: qsTr("The files keep what is already written. The running system stays as it is.")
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
    case "compare":
        return {
            doing: qsTr("Comparing a generation…"),
            quit: qsTr("Quit while a generation is being compared?"),
            effect: qsTr("The comparison stops. Nothing changes.")
        };
    case "delete-generation":
        return {
            doing: qsTr("Deleting a generation…"),
            quit: qsTr("Quit while a generation is being deleted?"),
            effect: qsTr("The generation can already be gone.")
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
    case "by-hand":
        return {
            doing: qsTr("Removing a package…"),
            quit: qsTr("Quit while a package is being removed?"),
            effect: qsTr("The profile stays as it was if the removal is not done yet.")
        };
    case "build-log":
        return {
            doing: qsTr("Reading a build log…"),
            quit: qsTr("Quit while a build log is being read?"),
            effect: qsTr("The log is cut off. Nothing changes.")
        };
    case "unit-log":
        return {
            doing: qsTr("Reading the log of a unit…"),
            quit: qsTr("Quit while the log of a unit is being read?"),
            effect: qsTr("The log is cut off. Nothing changes.")
        };
    case "unit":
        return {
            doing: qsTr("Changing a service…"),
            quit: qsTr("Quit while a service is being changed?"),
            effect: qsTr("systemd goes on with what it already started.")
        };
    case "own-files":
        return {
            doing: qsTr("Changing your files…"),
            quit: qsTr("Quit while your files are being changed?"),
            effect: qsTr("A file that is already written stays changed. The new value is not checked.")
        };
    case "git-fetch":
        return {
            doing: qsTr("Fetching from the git remote…"),
            quit: qsTr("Quit while git fetches?"),
            effect: qsTr("The fetch stops. No file of the flake changes.")
        };
    case "git-pull":
        return {
            doing: qsTr("Pulling the new commits…"),
            quit: qsTr("Quit while git pulls?"),
            effect: qsTr("The pull stops. Check the flake with git status in a terminal.")
        };
    case "undo-save":
        return {
            doing: qsTr("Undoing a save…"),
            quit: qsTr("Quit while a save is being undone?"),
            effect: qsTr("The older generation can already be the default at boot. Check the flake with git status in a terminal.")
        };
    case "guided-update":
        return {
            doing: qsTr("Updating and building the system…"),
            quit: qsTr("Quit while the system is being updated?"),
            effect: qsTr("The build stops. flake.lock can already have the new versions. The running system stays as it is.")
        };
    case "guided-apply":
        return {
            doing: qsTr("Applying the update…"),
            quit: qsTr("Quit while the update is being applied?"),
            effect: qsTr("A system that waits for your answer goes back to the previous one. A switch that already started can leave some services on the old version.")
        };
    case "undo-update":
        return {
            doing: qsTr("Undoing the update…"),
            quit: qsTr("Quit while the update is being undone?"),
            effect: qsTr("flake.lock keeps the new versions if it was not put back yet.")
        };
    case "impact":
        return {
            doing: qsTr("Checking the impact of the changes…"),
            quit: qsTr("Quit while the impact is being checked?"),
            effect: qsTr("The build stops. The running system stays as it is.")
        };
    case "customise":
        return {
            doing: qsTr("Building the customised package…"),
            quit: qsTr("Quit while the customised package is being built?"),
            effect: qsTr("The build stops. Nothing of the flake or the system changes.")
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
    case "dev-shell":
        return {
            doing: qsTr("Writing the files of the dev shell…"),
            quit: qsTr("Quit while the files of the dev shell are being written?"),
            effect: qsTr("New files can stay without a flake.lock. Nothing of the system changes.")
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
    case "fleet-upkeep":
        return {
            doing: qsTr("Maintaining the nodes of the fleet…"),
            quit: qsTr("Quit while nodes restart or collect garbage?"),
            effect: qsTr("The remaining nodes are left alone. A node that is restarting still comes back, and a garbage collection that started can go on.")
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
