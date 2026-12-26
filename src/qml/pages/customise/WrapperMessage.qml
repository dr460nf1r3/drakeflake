import org.kde.kirigami as Kirigami

import "../../components"

InlineMessage {
    id: message

    required property string unwrapped
    // A home only gets the package it lists, so a change of the program below never reaches the wrapper.
    property bool reachable: true

    signal unwrappedRequested

    type: Kirigami.MessageType.Information

    actions: [
        Kirigami.Action {
            text: qsTr("Customise %1…").arg(message.unwrapped)
            icon.name: "configure"
            visible: message.reachable

            onTriggered: message.unwrappedRequested()
        }
    ]
}
