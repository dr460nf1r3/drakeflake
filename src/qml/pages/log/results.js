.pragma library

// `operation` is empty when the Console was first opened after the run.
function finished(operation) {
    switch (operation) {
    case "apply":
    case "review-apply":
        return qsTr("Your changes are saved. Every step you chose worked.");
    case "rebuild":
        return qsTr("The rebuild finished.");
    case "generation":
        return qsTr("The generation was changed.");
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
