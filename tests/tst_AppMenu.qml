import QtQuick
import QtTest

import "../src/qml/components"
import "../src/qml/main"
import "../src/qml/main/sections.js" as Sections

Item {
    id: root

    width: 400
    height: 300

    QtObject {
        id: fakePage

        property int searches: 0

        function focusSearch(): void {
            fakePage.searches += 1;
        }
    }

    FakeModel {
        id: fakeFleet

        property bool available: true

        of: "FleetModel"
    }

    FakeApp {
        id: fakeApp

        property var activeFocusItem: root.Window.activeFocusItem

        function showMinimized(): void {
        }

        function toggleFullScreen(): void {
        }

        section: "options"
        pageStack: ({
                currentItem: fakePage,
                depth: 1
            })

        systemModel: FakeModel {
            property var capabilities: like("capabilities", {
                whole_system: true
            })

            of: "SystemModel"
        }
        settingsModel: FakeModel {
            property bool global_menu: false

            of: "SettingsModel"
        }
        changeModel: FakeModel {
            property int count: 0

            of: "ChangeModel"
        }
    }

    Component {
        id: menuComponent

        AppMenu {
            app: fakeApp
            generations: true
            width: root.width
        }
    }

    Component {
        id: fieldComponent

        MultiLineField {
            y: 100
            width: 200
            text: "alpha"
        }
    }

    SignalSpy {
        id: editedSpy

        signalName: "textEdited"
    }

    Component {
        id: shortcutsComponent

        Shortcuts {
            app: fakeApp
        }
    }

    Component {
        id: fakeGlobalMenu

        QtObject {
        }
    }

    TestCase {
        function init(): void {
            fakePage.searches = 0;
            fakeApp.shown = [];
            fakeApp.settingsModel.global_menu = false;
        }

        // The real mirror crashes offscreen, so a stand-in takes its place before the export.
        function test_turningTheGlobalMenuOffRemovesIt(): void {
            const menu = createTemporaryObject(menuComponent, root);
            menu.globalMenu = fakeGlobalMenu.createObject(null);

            fakeApp.settingsModel.global_menu = true;
            verify(!menu.visible);
            verify(menu.globalMenu !== null);

            fakeApp.settingsModel.global_menu = false;
            compare(menu.globalMenu, null);
            verify(menu.visible);
        }

        function test_eachKeyFiresOnceWhetherTheBarIsShownOrNot(): void {
            const menu = createTemporaryObject(menuComponent, root);
            createTemporaryObject(shortcutsComponent, root);

            keySequence(StandardKey.Find);
            compare(fakePage.searches, 1);
            keySequence(StandardKey.HelpContents);
            compare(fakeApp.shownOf("help").length, 1);

            menu.hiddenForShot = true;
            verify(!menu.visible);
            keySequence(StandardKey.Find);
            compare(fakePage.searches, 2);
            keySequence(StandardKey.HelpContents);
            compare(fakeApp.shownOf("help").length, 2);
        }

        function viewTitles(): var {
            const menu = createTemporaryObject(menuComponent, root);
            return titlesIn(menu.menus.find(entry => entry.title === "View"));
        }

        function titlesIn(menu: var): var {
            return Array.from({
                length: menu.count
            }, (_, index) => menu.itemAt(index)).reduce((titles, item) => titles.concat(item.subMenu ? titlesIn(item.subMenu) : item.section !== undefined && item.shown ? [item.action.text] : []), []);
        }

        function test_theViewMenuIsShortEnoughToScan(): void {
            const menu = createTemporaryObject(menuComponent, root);
            const view = menu.menus.find(entry => entry.title === "View");
            const entries = Array.from({
                length: view.count
            }, (_, index) => view.itemAt(index)).filter(item => item.text !== undefined);
            verify(entries.length <= 16, entries.length + " entries");
        }

        function test_aKeyWorksInAClosedSubmenu(): void {
            createTemporaryObject(menuComponent, root);
            keySequence(Sections.shortcut("inputs"));
            compare(fakeApp.section, "inputs");
            fakeApp.section = "options";
        }

        function test_theViewMenuFollowsTheSidebar(): void {
            fakeApp.fleetModel = fakeFleet;
            compare(viewTitles(), Sections.all().map(section => section.title));
        }

        function test_aSectionThisSystemLacksHasNoEntry(): void {
            fakeApp.fleetModel = null;
            verify(!viewTitles().includes("Fleet"));
            fakeApp.macos = true;
            verify(!viewTitles().includes("Impermanence"));
            verify(viewTitles().includes("Secrets"));
            fakeApp.macos = false;
        }

        function test_aHomeHasNoUsersOfItsOwn(): void {
            fakeApp.systemModel.capabilities = {
                whole_system: false
            };
            const titles = viewTitles();
            verify(!titles.includes("Home Manager"));
            verify(!titles.includes("Impermanence"));
            verify(titles.includes("Generations"));
            fakeApp.systemModel.capabilities = {
                whole_system: true
            };
        }

        function test_aHiddenSectionHasNoKey(): void {
            const menu = createTemporaryObject(menuComponent, root);
            keySequence(Sections.shortcut("generations"));
            compare(fakeApp.section, "generations");

            fakeApp.section = "options";
            menu.generations = false;
            keySequence(Sections.shortcut("generations"));
            compare(fakeApp.section, "options");
        }

        function test_editReachesTheFieldBehindTheOpenMenu(): void {
            const menu = createTemporaryObject(menuComponent, root);
            const field = createTemporaryObject(fieldComponent, root);
            const input = findChild(field, "input");
            input.forceActiveFocus();
            input.selectAll();
            editedSpy.target = field;

            mouseClick(menu.itemAt(0));
            tryVerify(() => menu.menus[0].opened);
            keyClick(Qt.Key_Right);
            tryVerify(() => menu.menus[1].opened);
            keyClick(Qt.Key_Right);
            tryVerify(() => menu.menus[2].opened, 2000, "Right stops at Edit");
            keyClick(Qt.Key_Left);
            tryVerify(() => menu.menus[1].opened);

            const items = Array.from({
                length: menu.menus[1].count
            }, (_, index) => menu.menus[1].itemAt(index));
            const cut = items.find(item => item.action?.text === "Cut");
            verify(cut.enabled);
            mouseClick(cut);
            tryCompare(field, "text", "");
            compare(editedSpy.count, 1);
            tryVerify(() => input.activeFocus);
        }

        name: "AppMenu"
        when: windowShown
    }
}
