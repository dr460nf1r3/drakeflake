pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

Item {
    id: icon

    // Empty for an app without an icon.
    required property string source

    implicitWidth: Kirigami.Units.iconSizes.large
    implicitHeight: Kirigami.Units.iconSizes.large
    Accessible.ignored: true

    Image {
        id: picture

        objectName: "appPicture"
        anchors.fill: parent
        source: icon.source
        sourceSize: Qt.size(64, 64)
        fillMode: Image.PreserveAspectFit
        asynchronous: true
        mipmap: true
    }

    Kirigami.Icon {
        objectName: "appFallback"
        anchors.fill: parent
        visible: picture.status === Image.Null || picture.status === Image.Error
        source: "package"
    }
}
