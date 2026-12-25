import org.kde.kirigami as Kirigami

Kirigami.Action {
    id: action

    required property var app

    text: qsTr("Binary Caches")
    icon.name: "internet-services"
    visible: action.app.systemModel.capabilities.whole_system
    tooltip: qsTr("Where Nix gets packages it does not build")

    onTriggered: action.app.showSection("caches")
}
