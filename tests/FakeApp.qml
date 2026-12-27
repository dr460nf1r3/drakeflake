import QtQuick
import QtTest

import "../src/qml/main"
import "../src/qml/main/helpers.js" as Helpers

// The window as the pages see it. A test sets only the models and members that it needs.
QtObject {
    id: root

    property QtObject optionModel: null
    property QtObject configuredModel: null
    property QtObject homeModel: null
    property QtObject treeModel: null
    property QtObject homeTreeModel: null
    property QtObject packageModel: null
    property QtObject changeModel: null
    property QtObject systemModel: null
    property QtObject consoleModel: null
    property QtObject setupModel: null
    property QtObject inputsModel: null
    property QtObject imagesModel: null
    property QtObject generationsModel: null
    property QtObject settingsModel: null
    property QtObject functionModel: null
    property QtObject searchModel: null
    property QtObject docsModel: null
    property QtObject persistenceModel: null
    property QtObject fleetModel: null
    property QtObject pullsModel: null
    property QtObject installedModel: null
    property QtObject dependenciesModel: null
    property QtObject vulnerabilityModel: null
    property QtObject unitsModel: null
    property QtObject upgradeModel: null
    property QtObject secretsModel: null
    property QtObject targetsModel: null
    property QtObject checkupModel: null
    property QtObject ownFilesModel: null
    property QtObject pinsModel: null
    property QtObject catalogModel: null
    property QtObject customiseModel: null
    property QtObject tourModel: null
    property var tour: null
    property QtObject rescueModel: null
    property QtObject devShellsModel: null
    property QtObject recipesModel: null
    property QtObject hardwareModel: null
    property var pageStack: null
    // Where the pages of `createPage` go.
    property Item pageParent: null
    property bool vibrancy: false
    property bool macos: false
    property bool programOutdated: false
    property bool setupOpen: false
    property bool hasHomeManager: false
    property string highlightTheme: ""
    property string section: ""
    property string packageQuery: ""
    property string packageView: "apps"
    property bool packageOnlyInstalled: false
    property var sectionPages: ({})
    readonly property Drafts drafts: Drafts {
        changes: root.changeModel
        target: "/flake#alpha"
    }
    // Each request to show something, with its arguments.
    property var shown: []
    readonly property TestCase test: TestCase {
        function test_each_model_is_a_fake_of_its_own_type(): void {
            const names = Object.keys(root).filter(name => name.endsWith("Model") && root[name] !== null);
            const types = names.map(name => (root[name].recorded ?? root[name]).of);
            compare(types, names.map(name => root.typeOf(name)));
        }

        name: "FakeApp"
    }

    function typeOf(name: string): string {
        const isOption = ["configuredModel", "homeModel", "treeModel", "homeTreeModel"].includes(name);
        return isOption ? "OptionModel" : name[0].toUpperCase() + name.slice(1);
    }

    function nameOf(model: var): string {
        return Object.keys(root).find(name => name.endsWith("Model") && model && root[name] === model) ?? "";
    }

    // The first argument of each request of one kind.
    function shownOf(what: string): var {
        return root.shown.filter(request => request[0] === what).map(request => request[1]);
    }

    function show(request: var): void {
        root.shown = root.shown.concat([request]);
    }

    function showSection(name: string): void {
        root.section = name;
        root.show(["section", name]);
    }

    function showOption(name: string, source: var, specialisation: var): void {
        root.show(["option", name, root.nameOf(source)]);
    }

    function revealOption(section: string, name: string, source: var, query: string): void {
        if (root.section !== section)
            root.showSection(section);
        root.showOption(name, source, "");
    }

    function showPackage(attr: string): void {
        root.show(["package", attr]);
    }

    function showCustomise(attr: string): void {
        root.show(["customise", attr]);
    }

    function showApp(attr: string, id: string): void {
        root.show(["app", attr, id]);
    }

    function showDoc(file: string, anchor: string): void {
        root.show(["doc", file]);
    }

    function showHelp(section: string): void {
        root.show(["help", section]);
    }

    function showSettings(tab: string): void {
        root.show(["settings", tab]);
    }

    function openExternal(url: string): void {
        root.show(["url", url]);
    }

    function showPreview(): void {
        root.show(["preview"]);
    }

    function startApply(mode: string): void {
        root.show(["apply", mode]);
    }

    function close(): void {
        root.show(["close"]);
    }

    function showPassiveNotification(text: string, time: var, action: var, callback: var): void {
        root.show(["notice", text]);
    }

    function docText(markdown: var): string {
        return Helpers.docText(markdown);
    }

    function guideText(markdown: var): string {
        return Helpers.guideText(markdown);
    }

    function createPage(component: Component, properties: var): var {
        return component.createObject(root.pageParent, Object.assign({
            width: root.pageParent?.width ?? 0,
            height: root.pageParent?.height ?? 0
        }, properties));
    }
}
