pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

Kirigami.Heading {
    id: heading

    // A word of `glossary.js` to explain behind the text.
    property string term: ""

    level: 4
    opacity: 0.8
    Layout.fillWidth: true
    Layout.topMargin: Kirigami.Units.largeSpacing
    wrapMode: Text.Wrap
    rightPadding: mark.room

    LabelTerm {
        id: mark

        label: heading
        term: heading.term
    }
}
