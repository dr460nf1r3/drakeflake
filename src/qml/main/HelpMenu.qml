pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls

KeyMenu {
    id: menu

    required property var app
    readonly property alias aboutAction: aboutAction
    readonly property alias helpAction: helpAction

    title: qsTr("Help")

    Controls.Action {
        id: helpAction

        text: qsTr("Help for This Page")
        shortcut: StandardKey.HelpContents

        onTriggered: menu.app.showHelp(menu.app.section)
    }

    Controls.Action {
        text: qsTr("DrakeFlake Documentation")

        onTriggered: menu.app.showHelp("docs")
    }

    Controls.Action {
        objectName: "menuTourAction"
        text: qsTr("Take the Tour")
        enabled: menu.app.tour?.available === true

        onTriggered: menu.app.tour.start()
    }

    Controls.Action {
        id: aboutAction

        objectName: "menuAboutAction"
        text: qsTr("About DrakeFlake")

        onTriggered: menu.app.showSection("about")
    }
}
