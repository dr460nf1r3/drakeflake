pragma ComponentBehavior: Bound

import org.kde.kirigami as Kirigami

import "../../main/kinds.js" as Kinds

Kirigami.PlaceholderMessage {
    id: placeholder

    required property var app
    readonly property var system: placeholder.app.systemModel
    readonly property bool canRebuild: placeholder.system.capabilities.rebuild.includes("switch")
    // Asking for the next boot and getting a button that switches at once would be another choice.
    readonly property string mode: placeholder.system.capabilities.rebuild.includes(placeholder.system.tried_mode) ? placeholder.system.tried_mode : "switch"
    readonly property bool unapplied: placeholder.system.unapplied.length > 0

    signal refused(string error)

    objectName: "nothingStaged"
    icon.name: placeholder.unapplied ? "document-save" : "dialog-ok-apply"
    text: {
        switch (placeholder.system.unapplied) {
        case "":
            return qsTr("Nothing staged");
        case Kinds.appliedNextBoot:
            return qsTr("Starts with the next boot");
        case Kinds.appliedUntilReboot:
            return qsTr("Active until the next boot");
        default:
            return qsTr("Saved, not applied");
        }
    }
    explanation: {
        if (placeholder.system.unapplied === Kinds.appliedNextBoot)
            return qsTr("Everything you staged is saved and built. Restart to use it.");
        if (placeholder.system.unapplied === Kinds.appliedUntilReboot)
            return qsTr("Everything you staged is in use. Rebuild and switch to keep it after a restart.");
        if (placeholder.unapplied)
            return qsTr("Everything you staged is in your files. Rebuild to use it.");
        return placeholder.canRebuild ? qsTr("Change options or add packages. They collect here until you apply them. You can still rebuild, for example after an update of the inputs.") : qsTr("Change options or add packages. They collect here until you apply them.");
    }

    helpfulAction: Kirigami.Action {
        enabled: placeholder.canRebuild && !placeholder.system.running
        text: {
            switch (placeholder.mode) {
            case "guard":
                return qsTr("Rebuild with a Safety Timer");
            case "test":
                return qsTr("Rebuild and Run Until Reboot");
            case "boot":
                return qsTr("Rebuild for the Next Boot");
            default:
                return qsTr("Rebuild and Switch");
            }
        }
        icon.name: "run-build-install"

        onTriggered: {
            const error = placeholder.system.rebuild(placeholder.mode);
            placeholder.refused(error);

            if (error.length === 0)
                placeholder.app.showSection("log");
        }
    }
}
