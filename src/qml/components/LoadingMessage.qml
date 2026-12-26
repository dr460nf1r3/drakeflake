pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

// Kirigami.LoadingPlaceholder holds a ProgressBar, and Breeze's logs "Cannot read property 'top' of null" while it is resized.
Kirigami.PlaceholderMessage {
    id: message

    property bool busy: true

    // Kirigami lets the explanation run over the whole width of the page.
    Component.onCompleted: {
        for (const child of message.children) {
            if (child instanceof Kirigami.SelectableLabel) {
                child.Layout.maximumWidth = Kirigami.Units.gridUnit * 40;
                child.Layout.alignment = Qt.AlignHCenter;
            }
        }
    }

    Controls.BusyIndicator {
        Layout.alignment: Qt.AlignHCenter
        visible: message.busy
        running: message.visible && message.busy
    }
}
