pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

// The title of a page in full, only while the toolbar has to cut it.
TextEdit {
    id: name

    required property Kirigami.Page owner
    // What the buttons of the toolbar take.
    property real taken: Kirigami.Units.gridUnit * 9

    visible: metrics.width > name.owner.width - name.taken
    text: name.owner.title
    readOnly: true
    selectByMouse: true
    wrapMode: TextEdit.WrapAnywhere
    textFormat: TextEdit.PlainText
    color: Kirigami.Theme.textColor
    selectionColor: Kirigami.Theme.highlightColor
    selectedTextColor: Kirigami.Theme.highlightedTextColor
    font.family: Kirigami.Theme.fixedWidthFont.family

    TextMetrics {
        id: metrics

        font.family: Kirigami.Theme.defaultFont.family
        font.pointSize: Kirigami.Theme.defaultFont.pointSize * 1.35
        text: name.owner.title
    }
}
