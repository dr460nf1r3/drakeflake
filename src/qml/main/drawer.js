.pragma library
.import org.kde.kirigami as Kirigami

// The action that Kirigami gives to an entry of the sidebar.
function actionOf(item) {
    return item.tAction;
}

function rowOf(item, action) {
    if (actionOf(item) === action)
        return item;

    for (const child of item.children) {
        const found = rowOf(child, action);
        if (found !== null)
            return found;
    }

    return null;
}

function iconsIn(item) {
    if (item instanceof Kirigami.Icon)
        return [item];

    return Array.from(item.children).reduce((found, child) => found.concat(iconsIn(child)), []);
}
