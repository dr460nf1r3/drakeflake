pragma ComponentBehavior: Bound

import QtQuick

// What concerns the whole window, below every page.
Item {
    id: footer

    required property var app
    required property real contentX
    required property real windowWidth
    readonly property real tourHeight: footer.app.tour.active ? tourLoader.height : 0

    height: footer.tourHeight + status.height

    Loader {
        id: tourLoader

        x: footer.contentX
        width: footer.windowWidth
        active: footer.app.tour.active

        sourceComponent: TourBar {
            app: footer.app
            pageX: footer.contentX
        }
    }

    StatusBar {
        id: status

        y: footer.tourHeight
        width: footer.width
        system: footer.app.systemModel
        consoleShown: footer.app.section === "log"
        pageCancels: Array.from(footer.app.pageStack.items).some(page => page.cancelsOperation === true)
        clear: footer.app.vibrancy
        reduceMotion: footer.app.reduceMotion
        contentX: footer.contentX
        windowWidth: footer.windowWidth

        onShowConsole: footer.app.showSection("log")
    }
}
