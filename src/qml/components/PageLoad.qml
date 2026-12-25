import QtQuick

// Says when a page asks for what it shows: once it is visible, for every target that gets ready, and after it got stale.
QtObject {
    id: content

    required property Item owner
    // Bound by a page about the target, which has nothing to load without one.
    property bool targetReady: true
    // Bound by a page that a run can change.
    property bool running: false
    // Anything else the page depends on.
    property string basis: ""
    // What is here stays when the page is shown again, until it gets stale.
    property bool loaded: false
    property bool stale: false
    readonly property Connections shown: Connections {
        function onVisibleChanged(): void {
            content.refresh();
        }

        target: content.owner
    }

    signal load

    function refresh(): void {
        if (!content.owner.visible || !content.targetReady || (content.loaded && !content.stale))
            return;

        content.stale = false;
        content.load();
    }

    function expire(): void {
        content.stale = true;
        Qt.callLater(content.refresh);
    }

    // Later, since the drop of the old target can still wait in the mailbox of the model.
    onTargetReadyChanged: Qt.callLater(content.refresh)
    onBasisChanged: content.expire()
    onRunningChanged: {
        if (!content.running)
            content.expire();
    }
    Component.onCompleted: content.refresh()
}
