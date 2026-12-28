pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami
import org.kde.syntaxhighlighting

import "components"
import "main"
import "main/helpers.js" as Helpers

Kirigami.ApplicationWindow {
    id: root

    required property var optionModel
    required property var configuredModel
    required property var homeModel
    required property var packageModel
    required property var changeModel
    required property var systemModel
    // Not `required`: a program with an older API_VERSION must still load far enough to show the rebuild banner.
    property var consoleModel: null
    property var treeModel: null
    property var homeTreeModel: null
    property var setupModel: null
    property var inputsModel: null
    property var imagesModel: null
    property var generationsModel: null
    property var settingsModel: null
    property var functionModel: null
    property var searchModel: null
    property var docsModel: null
    property var persistenceModel: null
    property var fleetModel: null
    property var pullsModel: null
    property var installedModel: null
    property var dependenciesModel: null
    property var vulnerabilityModel: null
    property var unitsModel: null
    property var upgradeModel: null
    property var secretsModel: null
    property var targetsModel: null
    property var checkupModel: null
    property var ownFilesModel: null
    property var pinsModel: null
    property var catalogModel: null
    property var customiseModel: null
    property var devShellsModel: null
    property var rescueModel: null
    property var tourModel: null
    property var recipesModel: null
    property var hardwareModel: null
    readonly property bool hasHomeManager: root.systemModel.home_users.length > 0
    // An older program with newer QML files lacks slots, so this must match API_VERSION (models/system.rs).
    readonly property int expectedApi: 89
    readonly property bool programOutdated: typeof root.systemModel.api_version !== "function" || root.systemModel.api_version() !== root.expectedApi
    readonly property string desktopHighlightTheme: root.matchingHighlightTheme(root.settingsModel.desktop_theme)
    readonly property bool macos: root.systemModel.capabilities.platform === "darwin"
    property bool vibrancy: false
    readonly property bool dirty: root.changeModel.count > 0
    readonly property bool fullscreen: root.visibility === Window.FullScreen
    property bool reduceTransparency: false
    property bool reduceMotion: false
    readonly property alias windowKeeper: windowState
    readonly property alias quitGuard: closeGuard
    readonly property alias targetGuard: switchGuard
    readonly property alias tour: guidedTour
    readonly property bool unifiedTitlebar: root.macos && root.vibrancy
    readonly property real titlebarHeight: root.unifiedTitlebar ? 28 : 0
    readonly property string highlightTheme: root.settingsModel.highlight_theme.length > 0 ? root.settingsModel.highlight_theme : root.desktopHighlightTheme
    readonly property ThemeColors consoleColors: ThemeColors {
        themeName: root.highlightTheme.length > 0 ? root.highlightTheme : Kirigami.ColorUtils.brightnessForColor(Kirigami.Theme.backgroundColor) === Kirigami.ColorUtils.Dark ? "Breeze Dark" : "Breeze Light"

        onAnsiChanged: root.consoleModel.set_console_palette(root.consoleColors.ansi.length > 0 ? root.consoleColors.ansi.concat([root.consoleColors.background.toString()]) : [])
    }
    property string section: "overview"
    property string optionQuery: ""
    readonly property Drafts drafts: Drafts {
        changes: root.changeModel
        target: root.systemModel.flake + "#" + root.systemModel.host
    }
    property string configuredQuery: ""
    property string homeQuery: ""
    property string optionNamespace: ""
    property bool optionOnlyUser: false
    property bool optionShowTemplated: false
    property string homeNamespace: ""
    property bool homeOnlyUser: false
    property bool homeShowTemplated: false
    property string packageQuery: ""

    // "apps" or "packages", empty until one is picked.
    property string packageView: ""
    property bool setupOpen: false
    readonly property Item setupItem: setupOverlay.page
    property bool packageOnlyInstalled: false
    property string functionQuery: ""
    readonly property alias sectionPages: navigation.sectionPages

    function docText(markdown: var): string {
        return Helpers.docText(markdown);
    }

    function guideText(markdown: var): string {
        return Helpers.guideText(markdown);
    }

    function openExternal(url: string): void {
        Helpers.openExternal(url);
    }

    function matchingHighlightTheme(desktop: string): string {
        return Helpers.matchingHighlightTheme(desktop, Repository.themes);
    }

    function createPage(component: Component, properties: var): var {
        return navigation.createPage(component, properties);
    }

    function showSection(name: string): void {
        navigation.showSection(name);
    }

    function showSettings(tab: string): void {
        navigation.showSettings(tab);
    }

    function openSection(name: string): void {
        navigation.openSection(name);
    }

    function showOption(name: string, source: var, specialisation: var): void {
        navigation.showOption(name, source, specialisation);
    }

    function revealOption(section: string, name: string, source: var, query: string): void {
        navigation.revealOption(section, name, source, query);
    }

    function showPackage(attr: string): void {
        navigation.showApp(attr, "", "about");
    }

    function showApp(attr: string, id: string): void {
        navigation.showApp(attr, id, "about");
    }

    function showCustomise(attr: string): void {
        navigation.showApp(attr, "", "customise");
    }

    function showFunction(path: string): void {
        navigation.showFunction(path);
    }

    function showDoc(file: string, anchor: string): void {
        navigation.showDoc(file, anchor);
    }

    function showHelp(section: string): void {
        Helpers.showHelp(root, section);
    }

    function showPreview(): void {
        navigation.showPreview();
    }

    function toggleFullScreen(): void {
        if (root.fullscreen)
            root.showNormal();
        else
            root.showFullScreen();
    }

    function reviewApply(mode: string): void {
        root.systemModel.review_apply(mode);
        root.showSection("log");
    }

    function startApply(mode: string): void {
        root.systemModel.apply(mode);

        if (mode !== "save")
            root.showSection("log");
    }

    title: root.programOutdated || root.systemModel.host.length === 0 ? qsTr("DrakeFlake") : qsTr("%1 — DrakeFlake").arg(root.systemModel.host)
    width: 1600
    height: 900
    minimumWidth: Kirigami.Units.gridUnit * 22
    minimumHeight: Kirigami.Units.gridUnit * 20
    visible: true
    pageStack.defaultColumnWidth: Kirigami.Units.gridUnit * 26
    pageStack.globalToolBar.style: Kirigami.ApplicationHeaderStyle.ToolBar
    pageStack.globalToolBar.showNavigationButtons: Kirigami.ApplicationHeaderStyle.ShowBackButton
    pageStack.globalToolBar.separatorVisible: !root.macos

    menuBar: AppMenu {
        app: root
        generations: root.systemModel.capabilities.generations
    }
    globalDrawer: NavigationDrawer {
        section: root.section
        windowWidth: root.width
        generations: root.systemModel.capabilities.generations
        hive: root.fleetModel !== null && root.fleetModel.available
        fleetCount: root.fleetModel !== null && !root.programOutdated ? root.fleetModel.attention_count : 0
        pullsCount: root.pullsModel !== null && !root.programOutdated ? root.pullsModel.waiting_count : 0
        changeCount: root.changeModel.count
        running: root.systemModel.running
        macos: root.macos
        // Kirigami places a non-modal drawer below a visible menu bar, as it does the page toolbar.
        toolBarHeight: root.pageStack.globalToolBar.preferredHeight - root.titlebarHeight
        vibrancy: root.vibrancy
        targets: root.targetsModel
        system: root.systemModel

        onSectionChosen: name => root.showSection(name)
        onTargetsRequested: root.showSettings("system")
        onTargetChosen: name => switchGuard.request(name)
    }
    header: WindowHeader {
        outdated: root.programOutdated
        consoleModel: root.consoleModel
        contentX: root.contentItem.x
        windowWidth: root.width
        topClearance: root.titlebarHeight
    }
    footer: WindowFooter {
        app: root
        contentX: root.contentItem.x
        windowWidth: root.width
    }

    onDirtyChanged: {
        if (!root.programOutdated)
            root.systemModel.set_window_dirty(root.dirty);
    }
    // Quitting beats the delayed save below: remember the place at once.
    onClosing: close => {
        windowState.save();
        closeGuard.intercept(close);
    }
    Component.onCompleted: {
        // First, so a model an older program lacks cannot stop the start and hide the rebuild banner.
        root.systemModel.ui_ready();
        root.showSection("overview");
        root.setupOpen = root.setupModel !== null && root.setupModel.needs_setup;
        if (!root.programOutdated)
            root.systemModel.set_window_dirty(root.dirty);
    }

    ThemeLinks {
        macos: root.macos
        theme: root.Kirigami.Theme
    }

    Binding {
        target: root
        property: "color"
        // Breeze draws the frame of an unchecked box a quarter of the way to the text colour, which a thinner tint hides.
        value: root.vibrancy ? (root.macos ? "transparent" : Qt.alpha(root.palette.window, 0.9)) : root.palette.window
    }

    Navigation {
        id: navigation

        app: root
    }

    WindowState {
        id: windowState

        objectName: "windowState"
        app: root
        availableWidth: Screen.desktopAvailableWidth
        availableHeight: Screen.desktopAvailableHeight
    }

    QuitGuard {
        id: closeGuard

        app: root
    }

    TargetGuard {
        id: switchGuard

        app: root
    }

    BackgroundRefresh {
        app: root
    }

    SafetyTimer {
        system: root.systemModel
    }

    Shortcuts {
        app: root
    }

    StagedNotice {
        app: root
    }

    TypeAhead {
        app: root
    }

    SetupOverlay {
        id: setupOverlay

        app: root
    }

    Tour {
        id: guidedTour

        app: root
    }

    SelfTestLoader {
        app: root
    }
}
