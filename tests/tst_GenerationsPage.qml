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

    FakeModel {
        id: fakeSystem

        property bool running: false
        property bool target_ready: true
        property var capabilities: fakeSystem.like("capabilities", {
            specialisations: true,
            generation_modes: ["switch", "test", "boot"]
        })
        property var calls: []

        function generation_action(id: int, action: string): void {
            fakeSystem.calls = fakeSystem.calls.concat([[id, action]]);
        }

        of: "SystemModel"
        helpers: ["calls"]
    }

    FakeModel {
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

        of: "GenerationsModel"
        helpers: ["finish"]
    }

    FakeRescue {
        id: fakeRescue
    }

    FakeApp {
        id: fakeApp

        systemModel: fakeSystem
        generationsModel: fakeGenerations
        rescueModel: fakeRescue
        section: "generations"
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
            fakeApp.shown = [];
            fakeRescue.active = false;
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
            compare(fakeApp.shownOf("notice").length, 1);
            verify(!page.specialisationSheet.visible);
        }

        function test_deleteIsTheLastButtonOfOneLine_data(): var {
            return [
                {
                    tag: "wide",
                    width: 1000
                },
                {
                    tag: "narrow",
                    width: 440
                }
            ];
        }

        function test_deleteIsTheLastButtonOfOneLine(data: var): void {
            root.width = data.width;
            const page = createTemporaryObject(pageComponent, root);
            fakeGenerations.finish(false);
            fakeGenerations.generations = [Object.assign({}, fakeGenerations.generations[0], {
                    current: false,
                    booted: false
                })];
            tryVerify(() => !!findChild(page, "deleteGeneration"));
            const remove = findChild(page, "deleteGeneration");
            const others = remove.parent.visibleChildren.filter(button => button !== remove);
            compare(others.length, 4);
            tryVerify(() => others.every(button => button.y === remove.y && button.x < remove.x));
            root.width = 1000;
        }

        function test_theButtonsLineUpWhereNothingCanBeDeleted(): void {
            const page = createTemporaryObject(pageComponent, root);
            fakeGenerations.finish(false);
            const other = Object.assign({}, fakeGenerations.generations[0], {
                current: false,
                booted: false
            });
            fakeGenerations.generations = [other, Object.assign({}, other, {
                    id: other.id - 1,
                    booted: true
                })];
            tryVerify(() => page.flickable.itemAtIndex(1) !== null);
            const at = row => findChild(page.flickable.itemAtIndex(row), "switchTo").mapToItem(page, 0, 0).x;
            tryVerify(() => at(0) === at(1));
            compare(findChild(page.flickable.itemAtIndex(1), "deleteGeneration").opacity, 0);
            verify(!findChild(page.flickable.itemAtIndex(1), "deleteGeneration").enabled);
        }

        function shownTexts(item: var): var {
            const own = item.visible && item.text !== undefined ? [item.text] : [];
            return Array.from(item.children ?? []).reduce((all, child) => all.concat(shownTexts(child)), own);
        }

        function test_theNoticeLeavesTheListAtItsTop(): void {
            const page = createTemporaryObject(pageComponent, root);
            waitForRendering(page);
            const height = page.flickable.headerItem.height;
            fakeGenerations.finish(false);
            const generation = fakeGenerations.generations[0];
            fakeGenerations.generations = Array.from({
                length: 30
            }, (_, at) => Object.assign({}, generation, {
                    id: 41 - at
                }));
            tryVerify(() => page.flickable.headerItem.height > height);
            wait(400);
            compare(page.flickable.contentY, page.flickable.originY);
        }

        function test_theBannerOfAnOlderStartLeavesTheListAtItsTop(): void {
            const page = createTemporaryObject(pageComponent, root);
            fakeGenerations.finish(true);
            waitForRendering(page);
            const height = page.flickable.headerItem.height;
            fakeRescue.start([]);
            tryVerify(() => page.flickable.headerItem.height > height);
            wait(400);
            compare(page.flickable.contentY, page.flickable.originY);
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
