import QtQuick

import "../../components"

FilterPicker {
    id: picker

    required property var system

    objectName: "userPicker"
    visible: picker.system.home_users.length > 1
    options: picker.system.home_users.map(name => ({
                value: name,
                label: name
            }))
    currentValue: picker.system.home_user
    purpose: qsTr("User")
    filterPlaceholder: qsTr("Filter users")

    onPicked: value => picker.system.select_home_user(value)
}
