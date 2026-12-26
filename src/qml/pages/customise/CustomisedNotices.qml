import QtQuick.Layouts
import org.kde.kirigami as Kirigami

ColumnLayout {
    id: notices

    required property var app

    visible: vanished.names.length + caughtUp.names.length > 0
    spacing: Kirigami.Units.largeSpacing

    VanishedNotice {
        id: vanished

        Layout.fillWidth: true
        app: notices.app
    }

    CaughtUpNotice {
        id: caughtUp

        app: notices.app
    }
}
