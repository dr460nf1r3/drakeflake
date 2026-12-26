pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

// The mark behind the first line of a label. The label keeps `room` free with its `rightPadding`.
Loader {
    id: slot

    required property Text label
    required property string term
    readonly property real room: (slot.item as Term)?.shown ? slot.width + Kirigami.Units.smallSpacing : 0

    active: slot.term.length > 0
    x: slot.label.leftPadding + slot.label.contentWidth + Kirigami.Units.smallSpacing
    y: slot.label.topPadding + (slot.label.contentHeight / Math.max(1, slot.label.lineCount) - slot.height) / 2

    sourceComponent: Term {
        term: slot.term
    }
}
