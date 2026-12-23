pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami

// Breeze draws the keys over a long text, and the macOS style keeps every menu at one width.
Controls.Menu {
    id: menu

    function widthOf(item: Item): real {
        const keys = (item as Controls.MenuItem)?.action?.shortcut;

        // A standard key is a number and short enough.
        const room = typeof keys === "string" && keys !== "" ? metrics.advanceWidth(keys) + Kirigami.Units.gridUnit : 0;
        return item.implicitWidth + room + menu.leftPadding + menu.rightPadding;
    }

    width: {
        let widest = menu.implicitWidth;
        for (let index = 0; index < menu.count; index++)
            widest = Math.max(widest, menu.widthOf(menu.itemAt(index)));
        return widest;
    }

    FontMetrics {
        id: metrics

        font: menu.font
    }
}
