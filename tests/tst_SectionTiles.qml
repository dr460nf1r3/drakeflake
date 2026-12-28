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

        vulnerabilityModel: scans
        functionModel: index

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

    FakeModel {
        id: scans

        property int scanned_at: 0
        property var rows: []

        function search(query: string, high: bool, hidden: bool): var {
            return scans.like("search", {
                rows: scans.rows
            });
        }

        of: "VulnerabilityModel"
        helpers: ["rows"]
    }

    FakeModel {
        id: index

        property string state: "loading"
        property int size: 0

        of: "FunctionModel"
    }

    FakeModel {
        id: hive

        property bool available: true
        property int attention_count: 0

        of: "FleetModel"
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
            compare(before.length, 12);
            compare(tiles.noteFor("options"), "Loading options…");
            verify(tiles.busyFor("options"));

            fakeApp.optionModel.size = 1200;
            fakeApp.optionModel.values_ready = true;
            fakeApp.changeModel.count = 2;

            const after = cards(tiles);
            compare(after.length, 12);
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

        function test_otherSectionsStandInForMissingOnes(): void {
            const tiles = createTemporaryObject(tilesComponent, root);
            const shown = cards(tiles).map(card => card.modelData.name);
            compare(shown, ["changes", "options", "home", "packages", "recipes", "functions", "inputs", "upgrade", "checkup", "pulls", "history", "docs"]);
            for (const name of ["changes", "recipes", "upgrade", "pulls", "docs", "checkup", "functions", "history", "installed"])
                verify(tiles.noteFor(name).length > 0, name + " says nothing");
        }

        function test_withoutASystemEveryTileStillSaysSomething(): void {
            fakeApp.systemModel.target_error = "The flake folder does not exist.";
            const tiles = createTemporaryObject(tilesComponent, root);
            for (const card of cards(tiles))
                verify(card.note.length > 0, card.modelData.name + " says nothing");
            fakeApp.systemModel.target_error = "";
        }

        function test_twelveTilesFillEveryRow_data(): var {
            const systems = [
                {
                    tag: "hive",
                    generations: true,
                    whole_system: true,
                    hive: true
                },
                {
                    tag: "no hive",
                    generations: true,
                    whole_system: true
                },
                {
                    tag: "home only",
                    generations: false,
                    whole_system: false
                },
                {
                    tag: "mac",
                    generations: false,
                    whole_system: true,
                    macos: true
                }
            ];
            return [].concat(...[[300, 1], [420, 2], [640, 3], [828, 4], [1600, 4]].map(([width, columns]) => systems.map(system => Object.assign({}, system, {
                        tag: system.tag + " " + width,
                        width: width,
                        columns: columns
                    }))));
        }

        function test_twelveTilesFillEveryRow(data: var): void {
            const before = fakeApp.systemModel.capabilities;
            fakeApp.macos = data.macos === true;
            fakeApp.fleetModel = data.hive === true ? hive : null;
            fakeApp.systemModel.capabilities = fakeApp.systemModel.like("capabilities", {
                generations: data.generations,
                whole_system: data.whole_system
            });
            const tiles = createTemporaryObject(tilesComponent, root, {
                width: data.width
            });
            verify(waitForRendering(tiles));
            const shown = cards(tiles);
            compare(shown.length, 12);
            compare(shown.some(card => card.modelData.name === "fleet"), data.hive === true);

            for (const card of shown) {
                compare(shown.filter(other => other.parent === card.parent).length, data.columns);
                verify(Math.abs(card.width - shown[0].width) <= 1, "uneven: " + shown.map(each => each.width));
            }
            fakeApp.macos = false;
            fakeApp.fleetModel = null;
            fakeApp.systemModel.capabilities = before;
        }

        function test_sectionsWithDataComeFirst(): void {
            fakeApp.systemModel.capabilities = fakeApp.systemModel.like("capabilities", {
                generations: true,
                whole_system: true
            });
            fakeApp.fleetModel = hive;
            const tiles = createTemporaryObject(tilesComponent, root);
            const has = name => tiles.entries.some(entry => entry.name === name);
            compare(tiles.entries.length, 12);
            verify(!has("vulnerabilities"), "nothing was scanned");
            verify(has("functions") && has("home") && !has("checkup"));

            scans.rows = [scans.like("search", {
                    rows: [
                        {
                            name: "openssl"
                        }
                    ]
                }).rows[0]];
            scans.scanned_at = 7;
            fakeApp.pullsModel.pulls = [
                {}
            ];
            fakeApp.systemModel.home_state = "available";
            compare(tiles.entries.length, 12);
            verify(has("vulnerabilities") && has("pulls") && has("home") && has("docs") && has("recipes"));
            verify(!has("functions"), "a section without data took a place");
            compare(tiles.noteFor("vulnerabilities"), "1 package affected");
            verify(tiles.accentFor("vulnerabilities"));

            scans.scanned_at = 0;
            scans.rows = [];
            fakeApp.pullsModel.pulls = [];
            fakeApp.systemModel.home_state = "none";
            fakeApp.fleetModel = null;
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
            compare(tiles.noteFor("upgrade"), "Not checked yet");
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
