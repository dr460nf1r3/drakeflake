pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

// Keep `visible` in sync with the field next to it: hidden items leave the grid.
Controls.Label {
    id: field

    // A word of `glossary.js` to explain behind the text.
    property string term: ""
    // Next to a control of one line. The default fits controls that go on below their first line.
    property bool centered: false

    Layout.alignment: Qt.AlignLeft | (field.centered ? Qt.AlignVCenter : Qt.AlignTop)
    Layout.topMargin: field.centered ? 0 : Kirigami.Units.smallSpacing
    opacity: 0.75
    rightPadding: mark.room

    LabelTerm {
        id: mark

        label: field
        term: field.term
    }
}
