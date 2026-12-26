.pragma library
.import "../main/helpers.js" as Helpers
.import "../main/kinds.js" as Kinds

function steps(test) {
    const catalog = () => test.app.catalogModel;
    const page = () => test.app.pageStack.items[1];
    const placeholder = () => test.findChild(page().flickable, "appsPlaceholder");
    const names = () => page().rows.map(app => app.name).join(", ");
    const iconOf = item => ["appThemeIcon", "appPicture", "appFallback"].filter(name => test.findChild(item, name).visible).join(", ");
    const tile = name => page().flickable.itemAtIndex(page().rows.findIndex(app => app.name === name));
    const kate = "kdePackages.kate";

    return [
        {
            name: "the packages section opens with the apps next to the list",
            run: () => {
                test.app.showSection("packages");
                test.check(test.app.pageStack.depth === 2 && placeholder() !== null, "apps not opened with the section");
                test.check(test.app.pageStack.currentIndex === 0, "the package list lost the focus");
            }
        },
        {
            name: "browse apps downloads nothing by itself",
            run: () => {
                const browse = test.app.sectionPages.packages.actions.find(action => action.objectName === "browseApps");
                test.check(browse.visible, "Browse Apps hidden");
                browse.trigger();
                test.check(test.app.pageStack.depth === 2, "Browse Apps opened a second copy");
            },
            until: () => catalog().state === Kinds.appsAbsent,
            then: () => {
                test.check(!catalog().downloading, "download started without a click");
                test.check(placeholder().visible && placeholder().helpfulAction.enabled, "no download offered");
            },
            delay: 800
        },
        {
            name: "screenshot apps before the download",
            run: () => test.shot("08d-apps-download"),
            delay: 500
        },
        {
            name: "a list that does not match its manifest is refused",
            skip: () => test.offline,
            run: () => placeholder().helpfulAction.trigger(),
            timeout: 60000,
            until: () => !catalog().downloading && (catalog().error !== "" || catalog().state === Kinds.appsReady),
            then: () => {
                test.check(catalog().error.includes("does not match the manifest"), "refusal: " + catalog().error);
                test.check(catalog().state === Kinds.appsAbsent && page().rows.length === 0, "refused list used: " + catalog().state);
                test.check(placeholder().visible && placeholder().helpfulAction.enabled, "no second try offered");
            },
            delay: 500
        },
        {
            name: "screenshot a refused list of apps",
            skip: () => test.offline,
            run: () => test.shot("08d-apps-refused"),
            delay: 500
        },
        {
            name: "download the list of apps",
            skip: () => test.offline,
            run: () => placeholder().helpfulAction.trigger(),
            timeout: 300000,
            until: () => catalog().state === Kinds.appsReady || catalog().error !== "",
            then: () => {
                test.check(catalog().error === "", "download failed: " + catalog().error);
                test.check(names() === "Firefox, Hello, Inkscape, Kate", "apps listed: " + names());
            },
            delay: 1000
        },
        {
            name: "screenshot apps",
            skip: () => test.offline,
            run: () => test.shot("08e-apps"),
            delay: 500
        },
        {
            name: "an app shows the icon of the theme, then its picture, then a package",
            skip: () => test.offline,
            until: () => iconOf(tile("Inkscape")) === "appPicture" && iconOf(tile("Firefox")) === "appPicture",
            then: () => {
                test.check(iconOf(tile("Kate")) === "appThemeIcon", "Kate, in the theme: " + iconOf(tile("Kate")));
                test.check(test.findChild(tile("Kate"), "appPicture").source.toString() === "", "picture loaded next to the icon of the theme");
                test.check(iconOf(tile("Hello")) === "appFallback", "Hello, with a refused name: " + iconOf(tile("Hello")));
            }
        },
        {
            name: "apps by category and search",
            skip: () => test.offline,
            run: () => {
                page().category = "utilities";
                test.check(names() === "Hello, Kate", "utilities: " + names());
                page().query = "editor";
                test.check(names() === "Kate", "editor: " + names());
                page().query = "no such app";
                test.check(page().rows.length === 0 && placeholder().visible, "no message without matches");
                test.check(!placeholder().helpfulAction.enabled, "download offered for a search without matches");
                page().query = "";
                page().category = "";
            },
            delay: 300
        },
        {
            name: "open an app",
            skip: () => test.offline,
            run: () => page().flickable.itemAtIndex(3).clicked(),
            timeout: 120000,
            until: () => test.app.packageModel.details(kate).state === "ready",
            then: () => {
                const details = test.app.pageStack.items[2];
                const description = test.findChild(details.flickable, "appDescription");
                test.check(details.attr === kate, "opened " + details.attr);
                test.check(test.findChild(details.flickable, "appHeading").text === "Kate", "app name missing");
                test.check(iconOf(details.flickable) === "appThemeIcon", "icon in the details: " + iconOf(details.flickable));
                test.check(test.shownAsPlainText(description) && description.text.includes("<b>This is not bold</b>"), "description: " + description.text);
            },
            delay: 800
        },
        {
            name: "screenshot app details",
            skip: () => test.offline,
            run: () => test.shot("08f-app-details"),
            delay: 500
        },
        {
            name: "add an app and undo",
            skip: () => test.offline,
            run: () => {
                const changes = test.app.changeModel;
                const before = changes.count;
                test.app.pageStack.items[2].stage(true);
                test.check(changes.package_state(kate) === Kinds.stagedAdd, "app not staged");
                changes.unstage("package:" + kate);
                test.check(changes.count === before, "app still staged");
            }
        },
        {
            name: "back from the apps",
            run: () => Helpers.popTo(test.app.pageStack, test.app.sectionPages.packages),
            delay: 300
        }
    ];
}
