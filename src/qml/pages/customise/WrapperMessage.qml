import org.kde.kirigami as Kirigami

Kirigami.InlineMessage {
    id: message

    required property string unwrapped

    signal unwrappedRequested

    type: Kirigami.MessageType.Information

    actions: [
        Kirigami.Action {
            text: qsTr("Customise %1…").arg(message.unwrapped)
            icon.name: "configure"

            onTriggered: message.unwrappedRequested()
        }
    ]
}
