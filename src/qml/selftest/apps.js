.pragma library
.import "../main/helpers.js" as Helpers
.import "../main/kinds.js" as Kinds

function steps(test) {
    const catalog = () => test.app.catalogModel;
    const section = () => test.app.sectionPages.packages;
    const views = () => test.findChild(section(), "packageViews");
    const packages = () => test.findChild(section(), "packageList");
    const page = () => test.findChild(section(), "appsView");
    const placeholder = () => test.findChild(page(), "appsPlaceholder");
    const names = () => page().rows.map(app => app.name).join(", ");
    const iconOf = item => ["appThemeIcon", "appPicture", "appFallback"].filter(name => test.findChild(item, name).visible).join(", ");
    const tile = name => page().flickable.itemAtIndex(page().rows.findIndex(app => app.name === name));
    const kate = "kdePackages.kate";
    const fills = () => page().flickable.width - page().flickable.cellWidth * page().flickable.columns < page().flickable.columns;

    return [
        {
            name: "the packages page opens the apps on request",
            run: () => {
                test.app.showSection("packages");
                views().picked("apps");
                test.check(test.app.pageStack.depth === 1, "the section starts with " + test.app.pageStack.depth + " columns");
            },
            until: () => page().visible && catalog().state === Kinds.appsAbsent,
            then: () => {
                test.check(!packages().visible, "all packages are shown next to the apps");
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
            name: "all packages work without the list of apps",
            run: () => views().picked("packages"),
            then: () => {
                test.check(!placeholder().visible && packages().visible, "all packages are not shown");
                test.check(packages().count > 0, "no packages without the list of apps");
                views().picked("apps");
                test.check(placeholder().visible, "the download is not offered again");
            },
            delay: 300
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
            name: "a narrow window has one column of apps",
            skip: () => test.offline,
            run: () => {
                test.check(page().flickable.columns >= 5 && fills(), "columns in a wide window: " + page().flickable.columns);
                test.app.width = 480;
            },
            until: () => page().flickable.columns === 1,
            then: () => test.check(fills(), "the cards leave a strip empty"),
            delay: 500
        },
        {
            name: "screenshot apps in a narrow window",
            skip: () => test.offline,
            run: () => test.shot("08e-apps-narrow"),
            delay: 500
        },
        {
            name: "a wide window has several columns again",
            skip: () => test.offline,
            run: () => test.restoreWindowSize(),
            until: () => page().flickable.columns >= 5,
            delay: 300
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
                test.check(placeholder().helpfulAction.text === "Search All Packages", "offered without matches: " + placeholder().helpfulAction.text);
            },
            delay: 500
        },
        {
            name: "screenshot apps without a match",
            skip: () => test.offline,
            run: () => test.shot("08e-apps-no-match"),
            delay: 300
        },
        {
            name: "all packages take over a search without an app",
            skip: () => test.offline,
            run: () => {
                page().query = "hello";
                page().allPackagesRequested("hello");
                test.check(packages().visible && test.app.packageQuery === "hello", "all packages search for " + test.app.packageQuery);
                test.check(test.app.packageModel.total > 0, "all packages have no hello");
                test.app.packageQuery = "";
                test.app.packageModel.search("");
                views().picked("apps");
                page().query = "";
                page().category = "";
            },
            delay: 300
        },
        {
            name: "each view of the packages keeps its query",
            skip: () => test.offline,
            run: () => {
                const search = test.findChild(section(), "appSearch");
                search.text = "editor";
                search.queryCommitted("editor");
                views().picked("packages");
                test.app.packageQuery = "hello";
                test.app.packageModel.search("hello");
                views().picked("apps");
                test.check(names() === "Kate" && search.text === "editor", "the apps lost their query: " + names());
                search.text = "";
                search.queryCommitted("");
                views().picked("packages");
                test.check(test.app.packageQuery === "hello" && test.app.packageModel.total < test.app.packageModel.size, "the packages lost their query");
                views().picked("apps");
            },
            delay: 300
        },
        {
            name: "an old list says that newer apps are missing",
            skip: () => test.offline,
            run: () => {
                test.check(test.findChild(page(), "appListDate").text.includes("26"), "date: " + test.findChild(page(), "appListDate").text);
                test.check(test.findChild(page(), "appListHint").text !== "", "no hint for a list of February 2026");
            }
        },
        {
            name: "open an app",
            skip: () => test.offline,
            run: () => page().flickable.itemAtIndex(3).clicked(),
            timeout: 120000,
            until: () => test.app.packageModel.details(kate).state === "ready",
            then: () => {
                const details = test.app.pageStack.items[1];
                const description = test.findChild(details.flickable, "appDescription");
                test.check(details.attr === kate, "opened " + details.attr);
                test.check(page().flickable.currentIndex === 3 && fills(), "the narrower grid lost the app");
                test.check(test.app.pageStack.depth === 2, "columns with the details: " + test.app.pageStack.depth);
                test.check(details.title === "Kate", "app name missing");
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
            name: "app details in a narrow window",
            skip: () => test.offline,
            run: () => test.app.width = 480,
            delay: 800
        },
        {
            name: "screenshot app details in a narrow window",
            skip: () => test.offline,
            run: () => {
                test.shot("08f-app-details-narrow");
                test.restoreWindowSize();
            },
            delay: 800
        },
        {
            name: "add an app and undo",
            skip: () => test.offline,
            run: () => {
                const changes = test.app.changeModel;
                const before = changes.count;
                test.app.pageStack.items[1].stage(true);
                test.check(changes.package_state(kate) === Kinds.stagedAdd, "app not staged");
                changes.unstage("package:" + kate);
                test.check(changes.count === before, "app still staged");
            }
        },
        {
            name: "a package replaces the details of the app",
            skip: () => test.offline,
            run: () => views().picked("packages"),
            until: () => packages().itemAtIndex(0) !== null,
            then: () => {
                const attr = packages().itemAtIndex(0).attr;
                packages().itemAtIndex(0).clicked();
                test.check(test.app.pageStack.depth === 2, "columns after the second details: " + test.app.pageStack.depth);
                test.check(test.app.pageStack.items[1].attr === attr, "the details still show " + test.app.pageStack.items[1].attr);
            },
            delay: 300
        },
        {
            name: "back from the apps",
            run: () => {
                Helpers.popTo(test.app.pageStack, section());
                test.app.packageQuery = "";
                test.app.packageModel.search("");
            },
            delay: 300
        }
    ];
}
