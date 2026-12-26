import QtQuick
import QtTest

import "../src/qml/main/sections.js" as Sections
import "../src/qml/pages/overview"

Item {
    id: root

    width: 900
    height: 600

    FakeApp {
        id: fakeApp

        property var opened: []

        function showSection(section: string): void {
            fakeApp.opened.push(section);
            fakeApp.sectionPages[section] = {
                pickedBasis: "current"
            };
        }

        systemModel: FakeModel {
            property bool target_ready: true
            property string target_error: ""
            property string home_state: "none"
            property string home_user: ""
            property var capabilities: like("capabilities", {
                generations: false,
                whole_system: true,
                images: true
            })

            of: "SystemModel"
        }
        generationsModel: FakeModel {
            property var generations: []

            of: "GenerationsModel"
        }
        inputsModel: FakeModel {
            property var inputs: []

            of: "InputsModel"
        }
        changeModel: FakeModel {
            property int count: 0

            of: "ChangeModel"
        }
        optionModel: FakeModel {
            property int size: 0
            property string error: ""
            property bool values_ready: false
            property string values_error: ""

            of: "OptionModel"
        }
        packageModel: FakeModel {
            property string error: ""
            property int total: 0
            property int installed_count: 0

            of: "PackageModel"
        }
        homeModel: FakeModel {
            property int size: 0
            property string error: ""

            of: "OptionModel"
        }
        functionModel: FakeModel {
            property string state: "loading"
            property int size: 0

            of: "FunctionModel"
        }
        upgradeModel: FakeModel {
            property bool checking: false
            property string basis: ""
            property string error: ""
            property var rows: []
            property var checks: []

            function check(basis: string): void {
                fakeApp.upgradeModel.checks.push(basis);
            }

            of: "UpgradeModel"
            helpers: ["checks"]
        }
        pullsModel: FakeModel {
            property var pulls: []
            property int waiting_count: 0

            of: "PullsModel"
        }
    }

    Component {
        id: tilesComponent

        SectionTiles {
            width: 800
            app: fakeApp
        }
    }

    TestCase {
        function test_aHomeHasNoTileForItsUsers(): void {
            const before = fakeApp.systemModel.capabilities;
            const tiles = createTemporaryObject(tilesComponent, root);
            verify(tiles.entries.some(entry => entry.name === "home"));
            fakeApp.systemModel.capabilities = {
                generations: true,
                images: false,
                whole_system: false
            };
            verify(!tiles.entries.some(entry => entry.name === "home"));
            verify(tiles.entries.some(entry => entry.name === "generations"));
            fakeApp.systemModel.capabilities = before;
        }

        function cards(tiles: var): var {
            const inside = parent => Array.from(parent.children).filter(child => child.modelData !== undefined);
            return [].concat(...inside(tiles).map(inside));
        }

        function test_aShortNoteStaysBelowItsTitle(): void {
            fakeApp.optionModel.size = 25589;
            fakeApp.optionModel.values_ready = false;
            const tiles = createTemporaryObject(tilesComponent, root);
            waitForRendering(tiles);
            const noteTop = card => {
                const line = card.contentItem.children[1];
                const label = line.children[line.children.length - 1];
                return label.mapToItem(card, 0, 0).y;
            };
            const all = cards(tiles);
            const options = all.find(card => card.modelData.name === "options");
            const same = all.filter(card => card.parent === options.parent);
            const lines = same.map(card => card.contentItem.children[1].children[1].lineCount);
            verify(Math.max(...lines) > Math.min(...lines), "no note of the row wraps");
            for (const card of same) {
                compare(card.contentItem.children[0].mapToItem(card, 0, 0).y, options.contentItem.children[0].mapToItem(options, 0, 0).y);
                compare(noteTop(card), noteTop(options));
            }
            fakeApp.optionModel.size = 0;
        }

        function test_loadingTicksKeepTheCards(): void {
            const tiles = createTemporaryObject(tilesComponent, root);
            const before = cards(tiles);
            compare(before.length, 23);
            compare(tiles.noteFor("options"), "Loading options…");
            verify(tiles.busyFor("options"));

            fakeApp.optionModel.size = 1200;
            fakeApp.optionModel.values_ready = true;
            fakeApp.changeModel.count = 2;

            const after = cards(tiles);
            compare(after.length, 23);
            for (let i = 0; i < after.length; ++i)
                verify(after[i] === before[i], "card " + i + " was rebuilt");
            compare(tiles.noteFor("options"), Number(1200).toLocaleString(Qt.locale(), "f", 0) + " options");
            verify(!tiles.busyFor("options"));
            verify(tiles.accentFor("changes"));
        }

        function test_aFailedHomeManagerReadStopsTheSpinner(): void {
            const tiles = createTemporaryObject(tilesComponent, root);
            fakeApp.systemModel.home_state = "available";
            fakeApp.systemModel.home_user = "alice";
            compare(tiles.noteFor("home"), "Loading alice…");
            fakeApp.homeModel.error = "broken";
            compare(tiles.noteFor("home"), "Could not load");
            verify(!tiles.busyFor("home"));
            fakeApp.homeModel.error = "";
            fakeApp.systemModel.home_state = "none";
        }

        function test_everySectionOfTheSidebarHasATile(): void {
            const tiles = createTemporaryObject(tilesComponent, root);
            const wanted = Sections.all().filter(entry => entry.viewOf === undefined && !["overview", "generations", "fleet"].includes(entry.name)).map(entry => entry.name);
            compare(cards(tiles).map(card => card.modelData.name), wanted);
            for (const name of wanted)
                verify(!["options", "home", "packages", "inputs"].includes(name) ? tiles.noteFor(name).length > 0 : true, name + " says nothing");
        }

        function test_withoutASystemEveryTileStillSaysSomething(): void {
            fakeApp.systemModel.target_error = "The flake folder does not exist.";
            const tiles = createTemporaryObject(tilesComponent, root);
            for (const card of cards(tiles))
                verify(card.note.length > 0, card.modelData.name + " says nothing");
            fakeApp.systemModel.target_error = "";
        }

        function test_noTileIsAloneInTheLastRow_data(): var {
            return [500, 640, 828].map(width => ({
                        tag: width,
                        width: width
                    }));
        }

        function test_noTileIsAloneInTheLastRow(data: var): void {
            const tiles = createTemporaryObject(tilesComponent, root, {
                width: data.width
            });
            verify(waitForRendering(tiles));
            for (const without of [[], ["generations"], ["generations", "impermanence"]]) {
                fakeApp.macos = without.includes("impermanence");
                fakeApp.systemModel.capabilities = fakeApp.systemModel.like("capabilities", {
                    generations: !without.includes("generations"),
                    whole_system: true
                });
                wait(50);
                const shown = cards(tiles);
                const last = shown[shown.length - 1];
                verify(shown.filter(card => card.parent === last.parent).length > 1 || last.width > data.width * 0.9, shown.length + " tiles leave one behind");
                verify(shown.every(card => card.x + card.width <= data.width + 1));
                const first = shown.filter(card => card.parent === shown[0].parent);
                verify(first.every(card => Math.abs(card.width - first[0].width) <= 1), "uneven: " + first.map(card => card.width));
            }
            fakeApp.macos = false;
            fakeApp.systemModel.capabilities = fakeApp.systemModel.like("capabilities", {
                generations: false,
                whole_system: true,
                images: true
            });
        }

        function test_generationsTileNeedsTheCapability(): void {
            const tiles = createTemporaryObject(tilesComponent, root);
            verify(!tiles.entries.some(entry => entry.name === "generations"));
        }

        function test_theUpgradeTileChecksTheNewestInputs(): void {
            const tiles = createTemporaryObject(tilesComponent, root);
            const model = fakeApp.upgradeModel;
            tiles.open("upgrade");
            compare(fakeApp.sectionPages.upgrade.pickedBasis, "newest");
            compare(model.checks, ["newest"]);

            model.basis = "newest";
            compare(tiles.noteFor("upgrade"), "Fits the newest inputs");
            model.rows = [
                {
                    blocks: true
                },
                {
                    blocks: false
                }
            ];
            compare(tiles.noteFor("upgrade"), "1 must change");
            verify(tiles.accentFor("upgrade"));
            tiles.open("upgrade");
            compare(model.checks.length, 1, "a known answer was checked again");

            model.basis = "current";
            verify(!tiles.accentFor("upgrade"), "an answer for the current inputs is shown for the newest");
        }

        function test_thePullsTileCountsWhatAnUpdateBrings(): void {
            const tiles = createTemporaryObject(tilesComponent, root);
            compare(tiles.noteFor("pulls"), "None tracked");
            fakeApp.pullsModel.pulls = [
                {},
                {}
            ];
            compare(tiles.noteFor("pulls"), "2 tracked");
            verify(!tiles.accentFor("pulls"));
            fakeApp.pullsModel.waiting_count = 1;
            compare(tiles.noteFor("pulls"), "1 ready to update");
            verify(tiles.accentFor("pulls"));
        }

        name: "SectionTilesTests"
        when: windowShown
    }
}
