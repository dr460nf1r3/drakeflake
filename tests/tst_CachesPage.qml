import QtQuick
import QtTest

import "../src/qml/pages"

Item {
    id: root

    property var calls: []
    property string staged: ""

    function record(call: string): void {
        root.calls = root.calls.concat([call]);
    }

    width: 900
    height: 800

    FakeCaches {
        id: fakeCaches
    }

    FakeModel {
        id: fakeInputs

        readonly property var caches: fakeCaches

        function load_caches(): void {
            root.record("load");
        }

        function test_cache(address: string): void {
            root.record("test " + address);
        }

        function look_up_cachix(name: string): void {
            root.record("look-up " + name);
        }

        of: "InputsModel"
    }

    FakeModel {
        id: fakeSystem

        property bool running: false
        property bool target_ready: true
        property string host: "alpha"

        of: "SystemModel"
    }

    FakeApp {
        id: fakeApp

        function showSection(name: string): void {
            root.record("show " + name);
        }

        function showPassiveNotification(text: string, time: string, action: string, callback: var): void {
            callback();
        }

        inputsModel: fakeInputs
        systemModel: fakeSystem

        changeModel: FakeModel {
            function stage_cache(address: string, key: string): string {
                root.staged = address + " " + key;
                return key.includes("bad") ? "This is not a key <b>." : "";
            }

            of: "ChangeModel"
        }
        optionModel: FakeModel {
            function open_in_editor(file: string, line: int): void {
                root.record("open " + file + ":" + line);
            }

            of: "OptionModel"
        }
    }

    Component {
        id: pageComponent

        CachesPage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    TestCase {
        function row(properties: var): var {
            return Object.assign({
                address: "https://cache.nixos.org",
                host: true,
                here: true,
                places: [],
                host_lacks_key: false,
                here_lacks_key: false,
                testable: true,
                test: null
            }, properties);
        }

        function show(properties: var): var {
            fakeCaches.rows = [row(properties)];
            const page = createTemporaryObject(pageComponent, root);
            verify(page !== null);
            return page;
        }

        function rowOf(page: var): var {
            const list = findChild(page, "cacheList");
            tryVerify(() => list.itemAtIndex(0) !== null);
            return list.itemAtIndex(0);
        }

        function sheetOf(page: var): var {
            page.actions.find(action => action.objectName === "addCache").trigger();
            const sheet = findChild(page, "addCacheSheet");
            tryCompare(sheet, "opened", true);
            return sheet;
        }

        function footer(sheet: var, name: string): var {
            return sheet.customFooterActions.find(action => action.objectName === name);
        }

        function init(): void {
            root.calls = [];
            root.staged = "";
            fakeSystem.running = false;
            fakeCaches.loaded = true;
            fakeCaches.enabled = true;
            fakeCaches.error = "";
            fakeCaches.looking = false;
            fakeCaches.cachix = null;
            fakeCaches.cachix_error = "";
        }

        function test_backLeadsToWhereItWasOpened(): void {
            const page = createTemporaryObject(pageComponent, root);
            const back = page.actions.find(action => action.objectName === "cachesBack");
            compare(back.text, "Back to Inputs");
            page.cameFrom = "installed";
            compare(back.text, "Back to Installed");
            back.trigger();
            compare(root.calls[root.calls.length - 1], "show installed");
        }

        function test_theSettingsAreReadOnceAndAgainAfterAnApply(): void {
            fakeCaches.loaded = false;
            show({});
            verify(root.calls.includes("load"));

            fakeCaches.loaded = true;
            root.calls = [];
            show({});
            compare(root.calls, []);
            fakeSystem.running = true;
            fakeSystem.running = false;
            tryVerify(() => root.calls.includes("load"));
        }

        function test_aCacheWithoutItsKeyIsMarked(): void {
            const cache = rowOf(show({
                here: false,
                host_lacks_key: true
            }));
            verify(findChild(cache, "cacheOfHost").visible);
            verify(!findChild(cache, "cacheHere").visible);
            verify(findChild(cache, "cacheKeyMissing").text.includes("alpha has no key"));
            verify(findChild(cache, "cacheDifference").text.includes("Not in use yet"));
            const add = findChild(cache, "addCacheKey");
            verify(add.visible && add.enabled);
        }

        function test_anotherMachineHasNoDifference(): void {
            fakeCaches.is_here = false;
            const cache = rowOf(show({
                here: false
            }));
            verify(!findChild(cache, "cacheDifference").visible);
            verify(!findChild(cache, "cacheKeyMissing").visible);
            fakeCaches.is_here = true;
        }

        function test_aCacheIsTestedOnRequest(): void {
            const page = show({});
            findChild(rowOf(page), "testCache").clicked();
            compare(root.calls, ["test https://cache.nixos.org"]);

            fakeCaches.rows = [row({
                    test: {
                        running: false,
                        error: "",
                        store_dir: "/nix/store",
                        priority: 40,
                        seconds: 0.12
                    }
                })];
            const text = findChild(rowOf(page), "cacheTest").text;
            verify(text.includes("120 ms") && text.includes("40") && text.includes("/nix/store"), text);

            fakeCaches.rows = [row({
                    test: {
                        running: false,
                        error: "No answer <b>",
                        store_dir: "",
                        priority: null,
                        seconds: 0
                    }
                })];
            compare(findChild(rowOf(page), "cacheTest").text, "No answer <b>");
        }

        function test_aPlaceOpensInTheEditor(): void {
            const cache = rowOf(show({
                places: [
                    {
                        file: "/flake/caches.nix",
                        line: 4,
                        display: "caches.nix",
                        local: true
                    }
                ]
            }));
            mouseClick(findChild(cache, "locationLink"));
            compare(root.calls, ["open /flake/caches.nix:4"]);
        }

        function test_withoutNixEnableNothingCanBeAdded(): void {
            fakeCaches.enabled = false;
            const page = show({});
            verify(findChild(page, "cachesDisabled").visible);
            verify(!page.actions.find(action => action.objectName === "addCache").enabled);
        }

        function test_aKnownCacheIsStagedWithItsKey(): void {
            const sheet = sheetOf(show({}));
            verify(findChild(sheet.contentItem, "cacheWarning").visible);
            verify(!footer(sheet, "stageCache").enabled);

            findChild(sheet.contentItem, "knownCaches").picked("https://nix-community.cachix.org");
            verify(footer(sheet, "stageCache").enabled);
            footer(sheet, "stageCache").trigger();
            compare(root.staged, "https://nix-community.cachix.org nix-community.cachix.org-1:key=");
            tryCompare(sheet, "opened", false);
        }

        function test_aLateAnswerKeepsWhatWasTyped(): void {
            const sheet = sheetOf(show({}));
            const address = findChild(sheet.contentItem, "newCacheAddress");
            address.text = "nix-community";
            footer(sheet, "lookUpCache").trigger();
            address.text = "https://cache.example.org";
            address.textEdited();
            fakeCaches.cachix = {
                address: "https://nix-community.cachix.org",
                keys: ["key"]
            };
            compare(address.text, "https://cache.example.org");
        }

        function test_aRunIsReadOnTheNextVisit(): void {
            const page = show({});
            page.visible = false;
            root.calls = [];
            fakeSystem.running = true;
            fakeSystem.running = false;
            compare(root.calls, []);
            page.visible = true;
            compare(root.calls, ["load"]);
            page.visible = false;
            page.visible = true;
            compare(root.calls, ["load"]);
        }

        function test_aCachixNameAsksForTheKey(): void {
            const sheet = sheetOf(show({}));
            const address = findChild(sheet.contentItem, "newCacheAddress");
            address.text = "beta";
            verify(footer(sheet, "lookUpCache") && !footer(sheet, "stageCache"));

            footer(sheet, "lookUpCache").trigger();
            compare(root.calls, ["look-up beta"]);
            fakeCaches.cachix_error = "Nothing there";
            verify(findChild(sheet.contentItem, "cacheError").visible);
            fakeCaches.cachix_error = "";

            fakeCaches.cachix = {
                address: "https://beta.cachix.org",
                keys: ["beta-1:one=", "beta-1:two="]
            };
            compare(address.text, "https://beta.cachix.org");
            compare(findChild(sheet.contentItem, "newCacheKey").text, "beta-1:one= beta-1:two=");

            address.text = "https://other.example.org";
            fakeCaches.cachix = Object.assign({}, fakeCaches.cachix);
            compare(address.text, "https://other.example.org");
        }

        function test_aRefusedKeyStaysInTheSheet(): void {
            const sheet = sheetOf(show({}));
            findChild(sheet.contentItem, "newCacheAddress").text = "https://cache.example.org";
            findChild(sheet.contentItem, "newCacheKey").text = "bad";
            footer(sheet, "stageCache").trigger();
            verify(sheet.opened);
            verify(findChild(sheet.contentItem, "cacheError").text.includes("&lt;b&gt;"));
        }

        name: "CachesPage"
        when: windowShown
    }
}
