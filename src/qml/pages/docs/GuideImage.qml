pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami

Item {
    id: frame

    required property url source
    required property string alt
    required property int preferredWidth
    required property int naturalWidth
    required property int naturalHeight
    readonly property bool ready: picture.status === Image.Ready
    // Qt logs the URL of a picture it cannot read, so only the page has to show it.
    readonly property bool failed: picture.status === Image.Error
    readonly property real fullWidth: frame.preferredWidth > 0 ? frame.preferredWidth : (picture.implicitWidth > 0 ? picture.implicitWidth : frame.naturalWidth)

    implicitHeight: frame.failed ? missing.implicitHeight : picture.height

    Image {
        id: picture

        objectName: "guidePicture"
        source: frame.source
        fillMode: Image.PreserveAspectFit
        mipmap: true
        // Without a preferred width the picture is shown at its natural size, so only a narrower one saves decoding.
        sourceSize.width: frame.preferredWidth > 0 ? Math.ceil(frame.preferredWidth * Screen.devicePixelRatio) : 0
        // Decoded off the interface thread, so long pages keep scrolling.
        asynchronous: true
        width: Math.min(frame.width, frame.fullWidth)

        // The parser's size reserves the space, so the text below does not jump when the image arrives.
        height: frame.failed ? 0 : frame.naturalWidth > 0 && frame.naturalHeight > 0 ? picture.width * frame.naturalHeight / frame.naturalWidth : (picture.implicitWidth > 0 ? picture.width * picture.implicitHeight / picture.implicitWidth : 0)
        opacity: frame.ready ? 1 : 0
        Accessible.name: frame.alt
        Accessible.role: Accessible.Graphic

        Behavior on opacity {
            NumberAnimation {
                duration: 150
            }
        }
    }

    Rectangle {
        anchors.fill: picture
        visible: frame.preferredWidth === 0 && !frame.failed
        color: "transparent"
        radius: Kirigami.Units.cornerRadius
        border.width: 1
        border.color: Qt.alpha(Kirigami.Theme.textColor, 0.12)
    }

    Controls.Label {
        id: missing

        objectName: "guidePictureMissing"
        width: frame.width
        visible: frame.failed
        text: qsTr("Picture missing: %1").arg(frame.alt)
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        color: Kirigami.Theme.disabledTextColor
    }
}
