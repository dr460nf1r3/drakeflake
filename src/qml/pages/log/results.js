.pragma library
.import "../../main/kinds.js" as Kinds

function generation(mode) {
    switch (mode) {
    case "boot":
        return qsTr("The generation starts with the next boot.");
    case "test":
        return qsTr("The generation is active until the next boot.");
    default:
        return qsTr("The generation is active.");
    }
}

// Empty when the run built no system.
function activated(mode) {
    switch (mode) {
    case "switch":
    case "guard":
        return qsTr("The new system is active.");
    case "boot":
        return qsTr("The new system starts with the next boot.");
    case "test":
        return qsTr("The new system is active until the next boot.");
    case "build":
        return qsTr("The new system is built. The running one stays as it is.");
    default:
        return "";
    }
}

// Why a cancelled run ended, when nobody pressed Cancel.
function stopped(reason) {
    switch (reason) {
    case Kinds.stopDeclined:
        return qsTr("You answered no, so it stopped there.");
    case Kinds.stopNoRights:
        return qsTr("Nothing was activated, because no administrator rights were given. The password was cancelled, wrong or too late.");
    case Kinds.stopWentBack:
        return qsTr("The new system was not kept. The previous one runs again.");
    default:
        return qsTr("Cancelled.");
    }
}

// `operation` is empty when the Console was first opened after the run.
function finished(operation, mode) {
    const system = activated(mode);

    switch (operation) {
    case "apply":
    case "review-apply":
        return system === "" ? qsTr("Your changes are saved.") : qsTr("Your changes are saved. %1").arg(system);
    case "rebuild":
        return system === "" ? qsTr("The rebuild finished.") : system;
    case "generation":
        return generation(mode);
    case "compare":
        return qsTr("The comparison is done. Nothing was changed.");
    case "delete-generation":
        return qsTr("The generation was deleted.");
    case "restore":
        return qsTr("The earlier settings are back in your files.");
    case "cleanup":
        return qsTr("The cleanup finished.");
    case "update-lock":
        return qsTr("The inputs were updated.");
    case "image":
        return qsTr("The image is built.");
    case "vm":
        return qsTr("The VM is starting in its own window.");
    case "git-fetch":
        return qsTr("The new commits were fetched.");
    case "git-pull":
        return qsTr("The new commits were pulled.");
    case "fleet-deploy":
        return qsTr("The deploy finished.");
    case "fleet-rollback":
        return qsTr("The node was rolled back.");
    case "fleet-bootstrap":
        return qsTr("NixOS is installed on the node.");
    default:
        return qsTr("The last operation finished.");
    }
}
