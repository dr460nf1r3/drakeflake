import QtQuick
import QtTest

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
            verify(tiles.entries.some(entry => entry.section === "home"));
            fakeApp.systemModel.capabilities = {
                generations: true,
                images: false,
                whole_system: false
            };
            verify(!tiles.entries.some(entry => entry.section === "home"));
            verify(tiles.entries.some(entry => entry.section === "generations"));
            fakeApp.systemModel.capabilities = before;
        }

        function cards(tiles: var): var {
            return tiles.children.filter(child => child.modelData !== undefined);
        }

        function test_loadingTicksKeepTheCards(): void {
            const tiles = createTemporaryObject(tilesComponent, root);
            const before = cards(tiles);
            compare(before.length, 11);
            compare(tiles.noteFor("options"), "Loading options…");
            verify(tiles.busyFor("options"));

            fakeApp.optionModel.size = 1200;
            fakeApp.optionModel.values_ready = true;
            fakeApp.changeModel.count = 2;

            const after = cards(tiles);
            compare(after.length, 11);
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

        function test_vibrancyMakesTheCardsTranslucent(): void {
            const tiles = createTemporaryObject(tilesComponent, root);
            const card = cards(tiles)[0];
            compare(card.background.color.a, 1);
            fakeApp.vibrancy = true;
            verify(card.background.color.a < 0.5);
            compare(card.background.shadow.size, 0);
            fakeApp.vibrancy = false;
        }

        function test_generationsTileNeedsTheCapability(): void {
            const tiles = createTemporaryObject(tilesComponent, root);
            verify(!tiles.entries.some(entry => entry.section === "generations"));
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
