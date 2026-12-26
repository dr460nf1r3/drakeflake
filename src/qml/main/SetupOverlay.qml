pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami

import "../pages"

Controls.Popup {
    id: popup

    required property var app
    readonly property var page: setupLoader.item

    // Not in the handler below, since closing deletes the page that runs it.
    function finish(): void {
        popup.app.setupModel.finish_setup();
        popup.app.setupOpen = false;
        popup.app.showSection("overview");
    }

    parent: Controls.Overlay.overlay
    x: 0
    y: 0
    width: popup.parent ? popup.parent.width : 0
    height: popup.parent ? popup.parent.height : 0
    modal: true
    focus: true
    closePolicy: Controls.Popup.NoAutoClose
    padding: 0
    visible: popup.app.setupOpen

    background: Rectangle {
        color: Kirigami.Theme.backgroundColor
    }
    contentItem: Loader {
        id: setupLoader

        active: popup.app.setupOpen
        focus: true

        sourceComponent: SetupPage {
            app: popup.app

            onFinished: popup.finish()
            onCancelled: popup.app.setupOpen = false
        }
    }
}
