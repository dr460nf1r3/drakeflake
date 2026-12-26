pragma ComponentBehavior: Bound

import QtQuick

// Selects the row of an option that was opened from elsewhere, once the list has laid it out.
Timer {
    id: marker

    property ListView list: null
    property string name: ""
    property int tries: 0

    function mark(list: var, name: string): void {
        marker.list = list as ListView;
        marker.name = name;
        marker.tries = 0;
        marker.restart();
    }

    function select(): bool {
        for (let index = 0; index < marker.list.count; index++) {
            // qmllint disable missing-property
            if (marker.list.itemAtIndex(index)?.["name"] !== marker.name)
                // qmllint enable missing-property
                continue;

            marker.list.currentIndex = index;
            marker.list.positionViewAtIndex(index, ListView.Contain);
            return true;
        }

        return false;
    }

    interval: 50

    onTriggered: {
        if (marker.list === null || marker.select())
            return;

        marker.tries++;
        if (marker.tries < 20)
            marker.restart();
    }
}
