pragma ComponentBehavior: Bound

import QtQuick

import "../../components"
import "lists.js" as Lists
import "places.js" as Places

Repeater {
    id: buttons

    required property var details

    model: {
        const page = buttons.details;
        const offered = [];

        if (Places.isSpecialisation(page.specialisation))
            return offered;

        if (Lists.canAdd(page, Places.isInstalled(page.info, page.specialisation)))
            offered.push("add");

        if (Lists.canRemove(page))
            offered.push("remove");

        return offered;
    }

    // Breeze logs an error for a button that a Repeater removes itself.
    delegate: Row {
        id: row

        required property string modelData
        readonly property bool adding: row.modelData === "add"

        LabelButton {
            objectName: row.adding ? "addToMyFile" : "removeFromMyFile"
            text: row.adding ? qsTr("Add to My File…") : qsTr("Remove from My File…")
            icon.name: row.adding ? "list-add" : "list-remove"

            onClicked: {
                const page = buttons.details;

                if (row.adding)
                    Lists.add(page.app, page.attr, page.specialisation);
                else
                    Lists.remove(page.app, page.attr);
            }
        }
    }
}
