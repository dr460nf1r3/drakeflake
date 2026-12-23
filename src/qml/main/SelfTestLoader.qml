pragma ComponentBehavior: Bound

import QtQuick

Loader {
    id: loader

    required property var app

    active: loader.app.systemModel.selftest("dir") !== ""
    source: Qt.resolvedUrl("../SelfTest.qml")

    Binding {
        target: loader.item
        property: "app"
        value: loader.app
        when: loader.status === Loader.Ready
    }
}
