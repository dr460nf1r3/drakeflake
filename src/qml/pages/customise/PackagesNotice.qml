pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

import "../../components"

// One action for each package.
Kirigami.InlineMessage {
    id: notice

    required property list<string> names
    required property string iconName
    // The text of the action of a package.
    required property var label

    signal picked(string attr)

    visible: notice.names.length > 0
    actions: buttons.instances

    Instantiator {
        id: buttons

        readonly property list<Kirigami.Action> instances: {
            const found = [];

            for (let i = 0; i < buttons.count; i++)
                found.push(buttons.objectAt(i));

            return found;
        }

        model: notice.names

        delegate: Kirigami.Action {
            required property string modelData

            text: notice.label(modelData)
            icon.name: notice.iconName

            onTriggered: notice.picked(modelData)
        }
    }
}
