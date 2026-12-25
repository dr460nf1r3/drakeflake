pragma ComponentBehavior: Bound

import QtQuick

import "../../components"
import "../../main/kinds.js" as Kinds
import "../pins/sources.js" as Sources
import "places.js" as Places

Repeater {
    id: moves

    required property var details
    readonly property var changes: moves.details.changes

    function move(from: string): void {
        moves.details.stage(true);

        if (moves.details.stageError.length === 0)
            moves.details.stageError = moves.changes.stage_package_in(moves.details.attr, false, from);
    }

    model: {
        const place = moves.details.specialisation;

        if (moves.details.pkgState !== "" || Places.isSpecialisation(place) || Places.isInstalled(moves.details.info, place))
            return [];

        // A user cannot take over a package from another channel.
        const pinned = Sources.labelOf(moves.changes.source_list(), moves.details.attr).length > 0;
        const system = {
            name: "",
            state: pinned ? "" : moves.changes.package_state(moves.details.attr)
        };
        return moves.details.scopes.concat([system]).filter(scope => scope.name !== place && !Places.isSpecialisation(scope.name) && (scope.state === Kinds.stagedAdd || scope.state === Kinds.stagedManaged));
    }

    // Breeze logs an error for a button that a Repeater removes itself.
    delegate: Row {
        id: row

        required property var modelData

        LabelButton {
            objectName: "movePackage"
            text: Places.moveLabel(row.modelData.name)
            icon.name: "go-next"

            onClicked: moves.move(row.modelData.name)
        }
    }
}
