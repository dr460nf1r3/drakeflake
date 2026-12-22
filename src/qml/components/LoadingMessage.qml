pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

// Kirigami.LoadingPlaceholder holds a ProgressBar, and Breeze's logs "Cannot read property 'top' of null" while it is resized.
Kirigami.PlaceholderMessage {
    id: message

    property bool busy: true

    Controls.BusyIndicator {
        Layout.alignment: Qt.AlignHCenter
        visible: message.busy
        running: message.visible && message.busy
    }
}
