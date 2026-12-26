import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

LoadingMessage {
    id: message

    required property DependencyTree tree
    readonly property var dependencies: message.tree.dependencies

    objectName: "dependencyPlaceholder"
    visible: message.dependencies.status !== "ready"
    busy: message.dependencies.status === "waiting" && message.tree.installed.error.length === 0
    icon.name: message.busy ? "" : "package"
    text: {
        switch (message.dependencies.status) {
        case "waiting":
            return message.busy ? qsTr("Reading the running system…") : qsTr("Cannot read the running system");
        case "unchecked":
            return qsTr("The new system is not known");
        default:
            return qsTr("Not found under this name");
        }
    }
    explanation: {
        switch (message.dependencies.status) {
        case "waiting":
            return Helpers.richText(message.tree.installed.error);
        case "unchecked":
            return qsTr("Click “Check Impact…” on the page with your changes. It builds the system without activating it.");
        default:
            return Helpers.fill(qsTr("This system has no package with the name %1. It can have another name in the store."), Helpers.richText(message.dependencies.wanted));
        }
    }

    helpfulAction: Kirigami.Action {
        enabled: message.dependencies.status === "missing" && !message.dependencies.of_staged
        text: qsTr("Search in Installed")
        icon.name: "search"

        onTriggered: {
            const name = message.dependencies.wanted;
            message.tree.app.showSection("installed");
            message.tree.app.sectionPages.installed.searchFor(name);
        }
    }
}
