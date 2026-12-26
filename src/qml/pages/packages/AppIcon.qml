pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

Item {
    id: icon

    // Both are empty for an app without an icon.
    required property string themeName
    required property string source

    // Kirigami looks for the name only while its icon is visible, so the icon stays until the name is missing.
    readonly property bool themed: icon.themeName.length > 0 && themeIcon.status !== Kirigami.Icon.Error

    implicitWidth: Kirigami.Units.iconSizes.large
    implicitHeight: Kirigami.Units.iconSizes.large
    Accessible.ignored: true

    Kirigami.Icon {
        id: themeIcon

        objectName: "appThemeIcon"
        anchors.fill: parent
        visible: icon.themed
        source: icon.themeName
    }

    Image {
        id: picture

        objectName: "appPicture"
        anchors.fill: parent
        visible: picture.status === Image.Ready
        source: icon.themed ? "" : icon.source
        sourceSize: Qt.size(64, 64)
        fillMode: Image.PreserveAspectFit
        asynchronous: true
        mipmap: true
    }

    Kirigami.Icon {
        objectName: "appFallback"
        anchors.fill: parent
        visible: !icon.themed && (picture.status === Image.Null || picture.status === Image.Error)
        source: "package"
    }
}
