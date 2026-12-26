pragma ComponentBehavior: Bound

import org.kde.kirigami as Kirigami

import "../../components"

LoadingMessage {
    id: placeholder

    required property bool reading
    required property bool hasFolder
    required property bool usable
    required property bool canStart
    required property bool canForget

    signal addRequested
    signal newRequested
    signal forgetRequested

    busy: placeholder.reading
    icon.name: placeholder.reading ? "" : "code-context"
    text: {
        if (placeholder.reading)
            return qsTr("Reading the dev shells…");

        if (!placeholder.hasFolder)
            return qsTr("No folder yet");

        return placeholder.usable ? qsTr("No dev shells here") : qsTr("The folder is gone");
    }
    explanation: {
        if (placeholder.reading)
            return qsTr("Nix evaluates the flake of the project. Nothing is built.");

        if (!placeholder.hasFolder)
            return qsTr("Add the folder of a project to see its dev shells, or an empty one to start a project.");

        return placeholder.usable ? qsTr("A dev shell brings the tools of a project together without installing them.") : qsTr("It was moved, renamed or deleted.");
    }

    helpfulAction: Kirigami.Action {
        enabled: !placeholder.reading && (!placeholder.hasFolder || (placeholder.usable ? placeholder.canStart : placeholder.canForget))
        text: {
            if (!placeholder.hasFolder)
                return qsTr("Add Folder…");

            return placeholder.usable ? qsTr("New Shell…") : qsTr("Remove From the List");
        }
        icon.name: {
            if (!placeholder.hasFolder)
                return "document-open-folder";

            return placeholder.usable ? "list-add" : "list-remove";
        }

        onTriggered: {
            if (!placeholder.hasFolder)
                placeholder.addRequested();
            else if (placeholder.usable)
                placeholder.newRequested();
            else
                placeholder.forgetRequested();
        }
    }
}
