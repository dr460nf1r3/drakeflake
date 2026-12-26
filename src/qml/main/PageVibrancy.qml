pragma ComponentBehavior: Bound

import QtQuick

// Reduce Transparency on macOS turns vibrancy off at runtime, so each page keeps what makes it solid again.
QtObject {
    id: vibrancy

    required property bool active
    readonly property var saved: new Map()

    function track(page: var): void {
        if (!page || vibrancy.saved.has(page))
            return;

        vibrancy.saved.set(page, {
            background: page.background,
            fills: []
        });
        page.globalToolBarItemChanged.connect(() => vibrancy.apply(page));
        vibrancy.apply(page);
    }

    function untrack(page: var): void {
        vibrancy.saved.delete(page);
    }

    function apply(page: var): void {
        const state = vibrancy.saved.get(page);

        if (!state || !page)
            return;

        if (!vibrancy.active) {
            page.background = state.background;
            for (const fill of state.fills)
                fill.item.color = fill.color;
            state.fills = [];
            return;
        }

        page.background = null;
        const header = page.globalToolBarItem;
        if (header && header.background)
            vibrancy.clearFills(header.background, state.fills);
    }

    function applyAll(): void {
        for (const page of vibrancy.saved.keys())
            vibrancy.apply(page);
    }

    function clearFills(item: Item, fills: var): void {
        if (item.color !== undefined && !fills.some(fill => fill.item === item)) {
            fills.push({
                item: item,
                color: Qt.rgba(item.color.r, item.color.g, item.color.b, item.color.a)
            });
            item.color = "transparent";
        }
        for (const child of item.children)
            vibrancy.clearFills(child, fills);
    }

    onActiveChanged: vibrancy.applyAll()
}
