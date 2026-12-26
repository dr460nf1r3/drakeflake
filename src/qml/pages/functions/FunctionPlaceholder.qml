pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../../main/kinds.js" as Kinds

LoadingMessage {
    id: placeholder

    required property var functions

    signal cleared

    busy: ![Kinds.functionsMissing, Kinds.functionsError, Kinds.functionsReady].includes(placeholder.functions.state)
    icon.name: placeholder.busy ? "" : placeholder.functions.state === Kinds.functionsMissing || placeholder.functions.state === Kinds.functionsError ? "data-error" : "search"
    text: {
        switch (placeholder.functions.state) {
        case Kinds.functionsMissing:
            return qsTr("The function index is not installed");
        case Kinds.functionsError:
            return qsTr("Could not read the function index");
        case Kinds.functionsReady:
            return qsTr("No matching functions");
        default:
            return qsTr("Reading the function index…");
        }
    }
    explanation: {
        switch (placeholder.functions.state) {
        case Kinds.functionsMissing:
            return Helpers.richText(qsTr("The package builds it. cargo build does not: in a development build, run scripts/function-index.sh once. Expected at: %1").arg(placeholder.functions.error));
        case Kinds.functionsError:
            return Helpers.richText(placeholder.functions.error);
        case Kinds.functionsReady:
            return qsTr("Try another name, a word from the description or a type such as “string -> list”.");
        default:
            return "";
        }
    }

    helpfulAction: Kirigami.Action {
        enabled: placeholder.functions.state === Kinds.functionsReady
        text: qsTr("Clear Search and Filters")
        icon.name: "edit-clear"

        onTriggered: placeholder.cleared()
    }
}
