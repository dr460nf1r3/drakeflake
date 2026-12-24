pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami

import "../../components"

Rectangle {
    id: card

    property alias model: list.model
    property alias delegate: list.delegate
    property alias listName: list.objectName
    readonly property alias count: list.count
    property alias hint: placeholder.text
    property alias hintExplanation: placeholder.explanation
    property bool hintShown: list.count === 0

    // A new array starts at the top without a current row, so a changed list takes both over.
    function show(rows: var): void {
        const top = list.contentY - list.originY;
        const current = list.model?.[list.currentIndex]?.path;

        list.model = rows;
        list.forceLayout();
        list.currentIndex = rows.findIndex(row => row.path === current);
        list.contentY = list.originY + top;
        list.returnToBounds();
    }

    radius: Kirigami.Units.cornerRadius
    color: Qt.alpha(Kirigami.Theme.backgroundColor, 0.6)
    border.width: 1
    border.color: Qt.alpha(Kirigami.Theme.textColor, 0.12)

    Controls.ScrollView {
        anchors.fill: parent
        anchors.margins: card.radius / 2

        ListView {
            id: list

            clip: true
            reuseItems: true
            currentIndex: -1

            Keys.onReturnPressed: (list.currentItem as Controls.ItemDelegate)?.clicked()
            Keys.onEnterPressed: (list.currentItem as Controls.ItemDelegate)?.clicked()

            ClearSelection {
                view: list
            }

            Kirigami.PlaceholderMessage {
                id: placeholder

                anchors.centerIn: parent
                width: parent.width - Kirigami.Units.gridUnit * 2
                visible: card.hintShown
            }
        }
    }
}
