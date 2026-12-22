pragma ComponentBehavior: Bound

import QtQuick

// QML has no clipboard API of its own, so the copy goes through a hidden text field.
TextEdit {
    id: clipboard

    function copyText(text: string): void {
        clipboard.text = text;
        clipboard.selectAll();
        clipboard.copy();
        clipboard.text = "";
    }

    visible: false
}
