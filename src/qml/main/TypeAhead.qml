pragma ComponentBehavior: Bound

import QtQuick

// Hands text typed on a page to its search field, which does not take the focus by itself.
Item {
    id: typeAhead

    required property var app

    function receive(event: var): void {
        const page = typeAhead.app.pageStack.currentItem;
        const isCommand = (event.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier)) !== 0;

        // A space presses the button that has the focus.
        if (isCommand || event.text.trim().length === 0 || /[\x00-\x1f\x7f]/.test(event.text))
            return;

        if (typeAhead.app.setupOpen || typeof page?.focusSearch !== "function")
            return;

        page.focusSearch();
        const field = typeAhead.app.activeFocusItem as TextInput;

        if (field === null)
            return;

        field.text = event.text;

        // Fields search on edits, and only typing counts as one.
        field.textEdited();
        event.accepted = true;
    }

    // Above every page, since at the start no page has the focus. The sidebar is a popup, which keeps its keys to itself.
    Component.onCompleted: {
        let top = typeAhead.app.contentItem;
        while (top.parent)
            top = top.parent;
        for (const holder of [top, typeAhead.app.globalDrawer.contentItem])
            holder.Keys.pressed.connect(typeAhead.receive);
    }
}
