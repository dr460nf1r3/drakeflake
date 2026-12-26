.pragma library

const WIDTH = 480;

// Items that end right of the window. What a scrolled or clipping parent cuts can be reached.
function beyond(item, found) {
    for (const child of item.children || []) {
        if (!child.visible || child.width === 0 || child.opacity === 0)
            continue;

        const right = child.mapToItem(null, child.width, 0).x;
        if (child.text && right > WIDTH + 1)
            found.push((child.objectName || String(child.text).slice(0, 40)) + " ends at " + Math.round(right));
        if (!child.clip || child.contentWidth === undefined || child.contentWidth <= child.width + 1)
            beyond(child, found);
    }
    return found;
}

function checked(test, name, open) {
    return [
        {
            name: name + " in a narrow window",
            run: open,
            delay: 1500
        },
        {
            name: "screenshot narrow " + name,
            run: () => test.shot("narrow-" + name),
            delay: 300
        },
        {
            name: name + " fits a narrow window",
            run: () => {
                const found = beyond(test.app.pageStack.items[0], []);
                test.check(found.length === 0, name + " does not fit " + WIDTH + " pixels: " + found.join(", "));
            }
        }
    ];
}

function steps(test) {
    const section = name => checked(test, name, () => test.app.showSection(name));
    const tab = name => checked(test, "settings-" + name, () => test.app.showSettings(name));
    const pages = test.isHive ? ["fleet"] : ["inputs", "generations", "cleanup", "actions", "upgrade", "checkup", "history", "pulls", "log"];
    const tabs = test.isHive ? [] : ["system", "app", "notifications", "integrations"];

    return [].concat([
        {
            name: "a narrow window",
            run: () => {
                test.app.width = WIDTH;
                test.app.height = 800;
            },
            delay: 800
        }
    ], ...pages.map(section), ...tabs.map(tab), [
        {
            name: "a wide window again",
            run: () => test.restoreWindowSize(),
            delay: 800
        }
    ]);
}
