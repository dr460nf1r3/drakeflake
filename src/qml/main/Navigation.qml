pragma ComponentBehavior: Bound

import QtQuick

import "helpers.js" as Helpers
import "sections.js" as Sections

// An item, not an object: the connections below need a default property.
Item {
    id: navigation

    required property var app
    readonly property var pageStack: navigation.app.pageStack

    // Recreating a section page would churn its toolbar action list, so each is created once.
    readonly property var sectionPages: ({})

    // Kirigami pushes Components with a non-visual parent, which logs a "not placed in the graphics scene" warning.
    function createPage(component: Component, properties: var): var {
        const page = component.createObject(navigation.pageStack, properties || {});
        pageVibrancy.track(page);
        return page;
    }

    function topPage(): var {
        return navigation.pageStack.items[navigation.pageStack.depth - 1];
    }

    function showSection(name: string): void {
        if (name === "docs" && navigation.app.section === "docs" && navigation.pageStack.depth > 1)
            return;

        navigation.openSection(name);

        if (navigation.app.section === "docs")
            navigation.showDoc("introduction.md", "");
    }

    function showSettings(tab: string): void {
        navigation.showSection("settings");
        navigation.sectionPages.settings.tab = tab;
    }

    function openSection(name: string): void {
        let component = pages.forSection(name);

        if (!component) {
            name = "overview";
            component = pages.overview;
        }

        navigation.app.section = name;

        Helpers.popToFirst(navigation.pageStack);

        let page = navigation.sectionPages[name];

        if (!page) {
            page = navigation.createPage(component);
            navigation.sectionPages[name] = page;
            pages.addHelp(page, name);
        }

        if (navigation.topPage() === page)
            navigation.pageStack.currentIndex = navigation.pageStack.depth - 1;
        else if (navigation.pageStack.depth === 0)
            navigation.pageStack.push(page);
        else
            navigation.pageStack.replace(page);
    }

    function showOption(name: string, source: var, specialisation: var): void {
        const model = source || navigation.app.optionModel;

        if (!Sections.showsOptions(navigation.app.section))
            navigation.showSection("options");

        const top = navigation.topPage();

        if (top && top.isOptionDetails) {
            top.options = model;
            top.show(name, specialisation || "");
            navigation.pageStack.currentIndex = navigation.pageStack.depth - 1;
        } else {
            Helpers.push(navigation.pageStack, navigation.createPage(pages.optionDetails, {
                options: model,
                optionName: name,
                specialisation: specialisation || ""
            }));
        }
    }

    // Opens an option that was found elsewhere, with the list on `query` and its row marked.
    function revealOption(section: string, name: string, source: var, query: string): void {
        const app = navigation.app;

        if (section === "home") {
            app.homeQuery = query;
            app.homeNamespace = "";
            app.homeOnlyUser = false;
        } else if (section === "configured") {
            app.configuredQuery = query;
        } else {
            app.optionQuery = query;
            app.optionNamespace = "";
            app.optionOnlyUser = false;
        }

        if (section !== "configured") {
            source.set_namespace("");
            source.set_only_user(false);
        }

        source.search(query);

        if (app.section !== section)
            navigation.showSection(section);

        rowMarker.mark(navigation.sectionPages[section]?.flickable, name);
        navigation.showOption(name, source, "");
    }

    function showApp(attr: string, id: string, tab: string): void {
        const details = navigation.pageStack.items[1];

        // What was opened from the details of another package is no column next to this one.
        if (details?.isPackageDetails)
            Helpers.popTo(navigation.pageStack, details);

        Helpers.showDetails(navigation.app, "packages", "isPackageDetails", pages.packageDetails, {
            tab: tab,
            appId: id,
            attr: attr
        });
    }

    function showFunction(path: string): void {
        Helpers.showDetails(navigation.app, "functions", "isFunctionDetails", pages.functionDetails, {
            path: path
        });
    }

    function showDoc(file: string, anchor: string): void {
        Helpers.showGuide(navigation.app, pages.guide, file, anchor);
    }

    function showPreview(mode: string): void {
        const resolved = mode || "";
        const top = navigation.topPage();

        if (top && top.isPreview) {
            top.pendingMode = resolved;
            top.refresh();
        } else {
            Helpers.push(navigation.pageStack, navigation.createPage(pages.preview, {
                pendingMode: resolved
            }));
        }
    }

    RowMarker {
        id: rowMarker
    }

    PageComponents {
        id: pages

        app: navigation.app
    }

    PageVibrancy {
        id: pageVibrancy

        active: navigation.app.vibrancy
    }

    // Kirigami deletes only the pages it created itself, and a section page is shown again later.
    Connections {
        function onPageRemoved(page: Item): void {
            if (Object.values(navigation.sectionPages).includes(page))
                return;
            pageVibrancy.untrack(page);
            page.destroy();
        }

        target: navigation.pageStack
    }
}
