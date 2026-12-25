import QtQuick
import QtQuick.Controls as Controls
import QtTest

import "../src/qml/pages"

Item {
    id: root

    function applicationWindow(): var {
        return {
            overlay: root.Controls.Overlay.overlay
        };
    }

    width: 1000
    height: 700

    QtObject {
        id: fakeSystem

        property bool running: false
        property var capabilities: ({
                specialisations: true,
                generation_modes: ["switch", "test", "boot"]
            })
        property var calls: []

        function generation_action(id: int, action: string): void {
            fakeSystem.calls = fakeSystem.calls.concat([[id, action]]);
        }
    }

    QtObject {
        id: fakeGenerations

        property bool generations_loading: false
        property var generations: []

        function load_generations(): void {
            fakeGenerations.generations_loading = true;
        }

        function finish(running: bool): void {
            fakeGenerations.generations = [
                {
                    id: 41,
                    date: 1766480000,
                    version: "26.05",
                    kernel: "6.18.2",
                    running: running,
                    current: true,
                    booted: true,
                    specialisations: ["gaming"],
                    running_specialisation: null
                }
            ];
            fakeGenerations.generations_loading = false;
        }
    }

    QtObject {
        id: fakeApp

        readonly property var systemModel: fakeSystem
        readonly property var generationsModel: fakeGenerations
        readonly property var pageStack: null
        readonly property bool vibrancy: false
        property string section: "generations"
        property var notes: []

        function showSection(name: string): void {
            fakeApp.section = name;
        }

        function showPassiveNotification(text: string): void {
            fakeApp.notes = fakeApp.notes.concat([text]);
        }
    }

    Component {
        id: pageComponent

        GenerationsPage {
            app: fakeApp
            anchors.fill: parent
        }
    }

    TestCase {
        function init(): void {
            fakeSystem.calls = [];
            fakeApp.notes = [];
            fakeGenerations.generations = [];
            fakeGenerations.generations_loading = false;
        }

        function test_theTrayAsksOnceTheListIsRead(): void {
            const page = createTemporaryObject(pageComponent, root);
            page.askSpecialisation("gaming");
            verify(!page.specialisationSheet.visible);
            fakeGenerations.finish(true);
            tryCompare(page.specialisationSheet, "opened", true);
            compare(page.specialisationSheet.chosen, "gaming");
            compare(fakeSystem.calls, []);

            page.specialisationSheet.customFooterActions[0].trigger();
            compare(fakeSystem.calls, [[41, "specialisation:gaming"]]);
            compare(fakeApp.section, "log");
        }

        function test_aNameThatIsGoneIsReported_data(): var {
            return [
                {
                    tag: "unknown name",
                    name: "travel",
                    running: true
                },
                {
                    tag: "no running generation",
                    name: "",
                    running: false
                }
            ];
        }

        function test_aNameThatIsGoneIsReported(data: var): void {
            const page = createTemporaryObject(pageComponent, root);
            page.askSpecialisation(data.name);
            fakeGenerations.finish(data.running);
            compare(fakeApp.notes.length, 1);
            verify(!page.specialisationSheet.visible);
        }

        function shownTexts(item: var): var {
            const own = item.visible && item.text !== undefined ? [item.text] : [];
            return Array.from(item.children ?? []).reduce((all, child) => all.concat(shownTexts(child)), own);
        }

        function test_aHomeIsInUseAndNeverBooted(): void {
            const before = fakeSystem.capabilities;
            fakeSystem.capabilities = {
                specialisations: false,
                generation_modes: ["switch"],
                whole_system: false
            };
            const page = createTemporaryObject(pageComponent, root);
            fakeGenerations.finish(true);
            tryVerify(() => shownTexts(page.flickable).includes("in use"));
            const texts = shownTexts(page.flickable);
            verify(!texts.includes("default at boot"));
            verify(!texts.includes("Boot"));
            fakeSystem.capabilities = before;
        }

        name: "GenerationsPage"
        when: windowShown
    }
}
