import QtQuick
import QtTest

import "../src/qml/components"

Item {
    id: root

    function explanations(run: var): var {
        return {
            run: run,
            load: null,
            trace: {
                running: false,
                error: "",
                state: "",
                places: []
            }
        };
    }

    function place(display: string, local: bool): var {
        return {
            file: "/flake/" + display,
            line: 3,
            display: display,
            local: local
        };
    }

    width: 900
    height: 700

    FakeModel {
        id: fakeConsole

        property var explanations: root.explanations(null)
        property var logs: []
        property int traces: 0

        function trace_error(): void {
            fakeConsole.traces += 1;
        }

        function show_unit_log(unit: string, ofUser: bool): void {
            fakeConsole.logs = fakeConsole.logs.concat([[unit, ofUser]]);
        }

        of: "ConsoleModel"
        helpers: ["logs", "traces"]
    }

    FakeModel {
        id: fakeSystem

        property bool running: false
        property var started: []

        function rebuild(mode: string): void {
            fakeSystem.started = fakeSystem.started.concat(mode);
        }

        function reload(): void {
            fakeSystem.started = fakeSystem.started.concat("reload");
        }

        function track_in_git(): void {
            fakeSystem.started = fakeSystem.started.concat("track");
        }

        of: "SystemModel"
        helpers: ["started"]
    }

    FakeModel {
        id: fakeOptions

        property int revision: 0
        property var opened: []

        function details(name: string): var {
            return name === "networking.hostName" ? fakeOptions.like("details", {
                name: name
            }) : {};
        }

        function open_in_editor(file: string, line: int): void {
            fakeOptions.opened = fakeOptions.opened.concat([[file, line]]);
        }

        of: "OptionModel"
        helpers: ["opened"]
    }

    FakeModel {
        id: fakeInstalled

        property string log: ""

        function show_build_log(path: string): void {
            fakeInstalled.log = path;
        }

        of: "InstalledModel"
        helpers: ["log"]
    }

    FakeModel {
        id: fakeChanges

        property var failed_check: null

        of: "ChangeModel"
    }

    FakeApp {
        id: fakeApp

        systemModel: fakeSystem
        consoleModel: fakeConsole
        optionModel: fakeOptions
        installedModel: fakeInstalled
        changeModel: fakeChanges
    }

    ErrorExplanation {
        id: card

        width: root.width
        app: fakeApp
        explained: fakeConsole.explanations.run
        trace: fakeConsole.explanations.trace
    }

    LoadExplanation {
        id: loadCard

        y: 400
        width: root.width
        app: fakeApp
    }

    TestCase {
        function init(): void {
            fakeConsole.explanations = root.explanations(null);
            fakeConsole.logs = [];
            fakeConsole.traces = 0;
            fakeSystem.running = false;
            fakeSystem.started = [];
            fakeOptions.opened = [];
            fakeInstalled.log = "";
            fakeApp.shown = [];
            fakeApp.packageQuery = "";
            fakeApp.packageView = "apps";
        }

        function explain(facts: var): void {
            fakeConsole.explanations = fakeConsole.like("explanations", {
                run: facts
            });
        }

        function text(): string {
            return findChild(card, "explanationText").text;
        }

        function buttons(): var {
            return Array.from(findChild(card, "explanationText").actions).filter(action => action.visible).map(action => action.objectName);
        }

        function press(name: string): void {
            const action = Array.from(findChild(card, "explanationText").actions).find(action => action.objectName === name);
            verify(action.visible && action.enabled, name);
            action.trigger();
        }

        function test_nothingIsShownWithoutAnExplanation(): void {
            verify(!card.visible);
            verify(!loadCard.visible);
        }

        function test_anUndefinedNameOpensItsFile(): void {
            explain({
                key: "undefined-variable",
                name: "pkgs",
                places: [root.place("own.nix", true)]
            });
            verify(card.visible);
            verify(text().includes("own.nix, line 3"));
            verify(text().includes("between its braces"));
            compare(buttons(), ["explainOpen"]);
            press("explainOpen");
            compare(fakeOptions.opened, [["/flake/own.nix", 3]]);
        }

        function test_aFileOutsideTheFlakeIsOnlyNamed(): void {
            explain({
                key: "undefined-variable",
                name: "foo",
                places: [root.place("/nix/store/x/a.nix", false)]
            });
            verify(text().includes("/nix/store/x/a.nix, line 3"));
            compare(buttons(), []);
        }

        function test_anUnknownErrorIsPlainText(): void {
            explain({
                key: "unknown",
                lines: ["error: <b>bold</b>", "<img src=\"file:///x\">"]
            });
            compare(buttons(), ["explainCopy"]);
            const quote = findChild(findChild(card, "explanationQuote"), "content");
            verify(quote.visible);
            compare(quote.textFormat, TextEdit.PlainText);
            compare(quote.text, "error: <b>bold</b>\n<img src=\"file:///x\">");
        }

        function test_markupInAFactIsEscaped_data(): var {
            return ["undefined-variable", "syntax", "missing-attribute", "unknown-option", "wrong-type", "conflict", "no-value", "recursion", "assertion", "refused", "broken", "hash-mismatch", "builder-failed", "collision", "network", "unit-failed", "untracked"].map(key => ({
                        tag: key
                    }));
        }

        function test_markupInAFactIsEscaped(data: var): void {
            const bad = "<b>x</b>";
            explain({
                key: data.tag,
                name: bad,
                detail: bad,
                names: [bad, bad],
                places: [root.place(bad, false)],
                lines: [bad],
                specified: bad,
                got: bad
            });
            verify(text().length > 0);
            verify(!text().includes("<b>"), text());
        }

        function test_aSettingIsOfferedOnlyWhenTheIndexHasIt(): void {
            explain({
                key: "conflict",
                name: "networking.hostName"
            });
            compare(buttons(), ["explainSetting"]);
            explain({
                key: "assertion",
                name: "services.gone",
                lines: ["services.gone is gone"]
            });
            compare(buttons(), ["explainUpgrade"]);
            press("explainUpgrade");
            compare(fakeApp.shownOf("section"), ["upgrade"]);
        }

        function test_aMissingPackageCanBeSearched(): void {
            explain({
                key: "missing-attribute",
                name: "vmi",
                inPackages: true
            });
            press("explainSearch");
            compare(fakeApp.packageQuery, "vmi");
            compare(fakeApp.packageView, "packages");
            compare(fakeApp.shownOf("section"), ["packages"]);
        }

        function test_aCollisionShowsBothPackages(): void {
            explain({
                key: "collision",
                names: ["vim-9.1", "neovim-0.11"],
                packages: ["vim", "neovim"]
            });
            press("explainPackage");
            press("explainOtherPackage");
            compare(fakeApp.shownOf("package"), ["vim", "neovim"]);
        }

        function test_aFailedBuildShowsItsLog(): void {
            explain({
                key: "builder-failed",
                name: "hello-2.12",
                derivation: "/nix/store/x-hello-2.12.drv",
                lines: ["make: *** [all] Error 1"]
            });
            compare(buttons(), ["explainBuildLog"]);
            press("explainBuildLog");
            compare(fakeInstalled.log, "/nix/store/x-hello-2.12.drv");
        }

        function test_failedUnitsShowTheirLogs(): void {
            explain({
                key: "unit-failed",
                names: ["a.service", "b.service"],
                ofUser: true
            });
            press("explainUnitLog");
            mouseClick(findChild(card, "explainOtherUnit"));
            compare(fakeConsole.logs, [["a.service", true], ["b.service", true]]);
            press("explainGoBack");
            compare(fakeApp.shownOf("section"), ["generations"]);
        }

        function test_aNetworkErrorIsTriedAgainTheSameWay(): void {
            explain({
                key: "network",
                name: "api.github.com",
                status: 403,
                retry: "build"
            });
            verify(text().includes("requests per hour"));
            press("explainRetry");
            explain({
                key: "network",
                name: "cache.nixos.org",
                retry: "load"
            });
            press("explainRetry");
            compare(fakeSystem.started, ["build", "reload"]);
        }

        function test_onlyTheOwnFileIsTracked(): void {
            explain({
                key: "untracked",
                name: "own.nix"
            });
            compare(buttons(), []);
            explain({
                key: "untracked",
                name: "drakeflake.nix",
                managed: true
            });
            press("explainTrack");
            compare(fakeSystem.started, ["track"]);
        }

        function test_nothingStartsWhileAnOperationRuns(): void {
            explain({
                key: "builder-failed",
                name: "hello"
            });
            fakeSystem.running = true;
            verify(!Array.from(findChild(card, "explanationText").actions).find(action => action.objectName === "explainBuildLog").enabled);
        }

        function test_aRecursionNamesTheFilesOnRequest(): void {
            explain({
                key: "recursion",
                names: ["networking.hostName"]
            });
            verify(text().includes("networking.hostName"));
            press("explainTrace");
            compare(fakeConsole.traces, 1);
            fakeConsole.explanations = fakeConsole.like("explanations", {
                run: {
                    key: "recursion"
                },
                trace: {
                    state: "places",
                    places: [root.place("a.nix", true), root.place("b.nix", true)]
                }
            });
            verify(text().includes("a.nix, line 3, b.nix, line 3"));
            compare(findChild(card, "explainPlace").text, "a.nix, line 3");
        }

        function test_aLoadErrorNobodyKnowsHasNoSecondCard(): void {
            fakeConsole.explanations = fakeConsole.like("explanations", {
                load: {
                    key: "unknown"
                }
            });
            verify(!loadCard.visible);
            fakeConsole.explanations = fakeConsole.like("explanations", {
                load: {
                    key: "syntax",
                    places: [root.place("own.nix", true)]
                }
            });
            verify(loadCard.visible);
        }

        name: "ErrorExplanation"
        when: windowShown
    }
}
