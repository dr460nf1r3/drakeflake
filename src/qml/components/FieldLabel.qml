pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts

// Keep `visible` in sync with the field next to it: hidden items leave the grid.
Controls.Label {
    id: field

    // A word of `glossary.js` to explain behind the text.
    property string term: ""
    property Item next: null
    // The first control of the item behind it, whose text stands on the same line.
    property Item beside: null

    function align(): void {
        if (field.parent === null || field.parent instanceof ColumnLayout)
            return;

        const siblings = Array.from(field.parent.children);
        field.next = siblings[siblings.indexOf(field) + 1] ?? null;
        field.beside = field.firstLine(field.next);
    }

    // A positioner or a layout has no baseline of its own.
    function firstLine(item: Item): Item {
        if (item === null || !item.visible)
            return null;

        if (item.baselineOffset > 0)
            return item;

        for (const child of item.children) {
            const found = field.firstLine(child);
            if (found !== null)
                return found;
        }

        return null;
    }

    Layout.alignment: Qt.AlignLeft | Qt.AlignTop
    Layout.topMargin: field.beside === null ? 0 : Math.max(0, field.beside.baselineOffset - field.baselineOffset)
    opacity: 0.75
    rightPadding: mark.room

    Component.onCompleted: field.align()

    Connections {
        function onVisibleChildrenChanged(): void {
            Qt.callLater(field.align);
        }

        target: field.next
    }

    LabelTerm {
        id: mark

        label: field
        term: field.term
    }
}
