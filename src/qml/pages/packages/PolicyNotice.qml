pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

Kirigami.InlineMessage {
    id: notice

    required property var packages
    required property var changes
    // Empty for every staged package.
    property string attr: ""
    property var dismissed: []
    readonly property var problem: {
        void notice.packages.revision;
        void notice.changes.revision;

        const open = notice.packages.problems(notice.attr).filter(problem => !notice.dismissed.includes(notice.keyOf(problem)));
        return open.find(problem => problem.kind !== "broken") ?? open[0] ?? null;
    }
    readonly property alias dialog: policyDialog

    function keyOf(problem: var): string {
        return problem.kind + ":" + problem.attr;
    }

    objectName: "policyNotice"
    visible: notice.problem !== null
    type: Kirigami.MessageType.Warning
    text: {
        switch (notice.problem?.kind) {
        case "unfree":
            return Helpers.richText(qsTr("%1 is unfree, and your configuration does not allow it. The build will fail.").arg(notice.problem.attr));
        case "insecure":
            return Helpers.richText(qsTr("%1 has known security problems, and your configuration does not allow it. The build will fail.").arg(notice.problem.attr));
        case "broken":
            return Helpers.richText(qsTr("%1 is marked as broken in nixpkgs. The build will fail.").arg(notice.problem.attr));
        default:
            return "";
        }
    }

    // The built-in close button writes `visible` and ends its binding.
    actions: [
        Kirigami.Action {
            visible: notice.problem !== null && notice.problem.kind !== "broken"
            text: qsTr("Allow…")
            icon.name: "lock"

            onTriggered: policyDialog.show(notice.problem)
        },
        Kirigami.Action {
            text: qsTr("Dismiss")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: notice.dismissed = notice.dismissed.concat([notice.keyOf(notice.problem)])
        }
    ]

    PolicyDialog {
        id: policyDialog

        changes: notice.changes
    }
}
