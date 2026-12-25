import "../../components"

LabelButton {
    id: button

    // Null until the files were read.
    required property var place

    objectName: "removeOwnEntry"
    visible: button.place !== null && button.place.files.length > 0
    enabled: button.place !== null && button.place.removal.length === 0
    text: qsTr("Remove from My File…")
    icon.name: "edit-delete"
}
