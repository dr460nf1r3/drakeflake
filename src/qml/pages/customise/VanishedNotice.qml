pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

import "../../main/helpers.js" as Helpers

// An update of the inputs can take an argument away. Nix would only say so at the next rebuild.
Kirigami.InlineMessage {
    id: notice

    required property var app
    readonly property var vanished: notice.app.customiseModel?.vanished ?? {}
    readonly property list<string> names: Object.keys(notice.vanished)

    function describe(attr: string): string {
        const lost = notice.vanished[attr];

        if (!lost)
            return qsTr("The customised package %1 is no longer in nixpkgs, so the next rebuild fails.").arg(attr);

        return Helpers.fill(qsTr("%1 no longer has the arguments your customisation sets, so the next rebuild fails: %2."), attr, lost.join(", "));
    }

    visible: notice.names.length > 0
    type: Kirigami.MessageType.Warning
    text: Helpers.richLines(notice.names.map(attr => notice.describe(attr)))
    actions: openers.instances

    Instantiator {
        id: openers

        readonly property list<Kirigami.Action> instances: {
            const found = [];

            for (let i = 0; i < openers.count; i++)
                found.push(openers.objectAt(i));

            return found;
        }

        model: notice.names

        delegate: Kirigami.Action {
            required property string modelData

            text: qsTr("Open %1").arg(modelData)
            icon.name: "package"

            onTriggered: notice.app.showPackage(modelData)
        }
    }
}
