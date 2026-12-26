import QtQuick
import QtTest

import "../src/qml/pages/overview/results.js" as Search

Item {
    id: root

    width: 200
    height: 200

    FakeApp {
        id: fakeApp

        optionModel: FakeOptions {
        }
        configuredModel: FakeTop {
        }
        homeModel: FakeOptions {
        }
        functionModel: FakeTop {
            of: "FunctionModel"
        }
        packageModel: FakeTop {
            property var overview_commands: ({
                    command: "",
                    attrs: []
                })

            of: "PackageModel"
        }
        searchModel: FakeModel {
            property var flake_hits: like("flake_hits", {})

            of: "SearchModel"
        }
        inputsModel: FakeModel {
            property var inputs: []

            of: "InputsModel"
        }
        recipesModel: FakeModel {
            property var list: null

            of: "RecipesModel"
        }
        generationsModel: FakeModel {
            property var generations: []
            property var history: []

            of: "GenerationsModel"
        }
        systemModel: FakeModel {
            property string kind: "nixos"
            property string home_user: "alice"
            property var capabilities: ({})

            of: "SystemModel"
        }
    }

    TestCase {
        function init(): void {
            for (const model of [fakeApp.optionModel, fakeApp.packageModel, fakeApp.functionModel])
                answer(model, [], 0);
            fakeApp.hasHomeManager = false;
            fakeApp.homeModel.size = 0;
            fakeApp.packageModel.overview_commands = {
                command: "",
                attrs: []
            };
            fakeApp.systemModel.kind = "nixos";
            fakeApp.systemModel.capabilities = {
                whole_system: true,
                generations: true,
                images: true,
                rebuild: ["switch", "boot", "test", "build"]
            };
        }

        function answer(model: var, rows: var, hits: int): void {
            model.rows = rows;
            model.hits = hits;
        }

        function groupByKey(groups: var, key: string): var {
            const found = groups.find(group => group.key === key);
            verify(found !== undefined, "no group " + key);
            return found;
        }

        function test_optionGroupConfigured(): void {
            answer(fakeApp.optionModel, [
                {
                    name: "services.foo",
                    summary: "summary",
                    value: "true",
                    defined_in: "flake.nix"
                }
            ], 7);
            let grouped = Search.optionGroup("configured", "T", qsTr("All %1 in X"), fakeApp.optionModel, "q", "configured", name => name);
            compare(grouped.items.length, 1);
            compare(grouped.items[0].title, "services.foo");
            compare(grouped.items[0].subtitle, qsTr("Set in %1").arg("flake.nix"));
            compare(grouped.items[0].trailing, "true");
            compare(grouped.items[0].mono, true);
            compare(grouped.items[0].open.kind, "configured");
            compare(grouped.items[0].open.name, "services.foo");
            compare(grouped.more, qsTr("All %1 in X").arg("7"));
            compare(grouped.moreOpen.query, "q");
        }

        function test_optionGroupPlainSubtitle(): void {
            answer(fakeApp.optionModel, [
                {
                    name: "services.foo",
                    summary: "summary",
                    value: "true"
                }
            ], 1);
            let grouped = Search.optionGroup("options", "T", qsTr("All %1 in X"), fakeApp.optionModel, "q", "option", name => name);
            compare(grouped.items[0].subtitle, "summary");
        }

        function test_packageGroupMapsRows(): void {
            answer(fakeApp.packageModel, [
                {
                    attr: "firefox",
                    description: "browser",
                    installed: true
                }
            ], 1);
            let grouped = Search.packageGroup(fakeApp, "fox");
            compare(grouped.items.length, 1);
            compare(grouped.items[0].title, "firefox");
            compare(grouped.items[0].trailing, qsTr("installed"));
            compare(grouped.items[0].open.kind, "package");
            compare(grouped.items[0].open.attr, "firefox");
            compare(grouped.moreOpen.section, "packages");
        }

        function test_commandGroupMatches(): void {
            fakeApp.packageModel.overview_commands = {
                command: "git",
                attrs: ["git"]
            };
            let grouped = Search.commandGroup(fakeApp, "git");
            verify(grouped !== null);
            compare(grouped.items.length, 1);
            compare(grouped.items[0].open.attr, "git");
            compare(Search.commandGroup(fakeApp, "vim"), null);
        }

        function test_sourceGroupShowsAttributesAndValues(): void {
            fakeApp.searchModel.flake_hits = {
                query: "ssh",
                total: 2,
                hits: [
                    {
                        file: "/f/hosts/a.nix",
                        display: "hosts/a.nix",
                        line: 4,
                        kind: "attribute",
                        path: "services.openssh.enable",
                        snippet: "true"
                    },
                    {
                        file: "/f/hosts/a.nix",
                        display: "hosts/a.nix",
                        line: 9,
                        kind: "value",
                        path: "environment.systemPackages",
                        snippet: "pkgs.sshfs"
                    }
                ]
            };
            let grouped = Search.sourceGroup(fakeApp, "ssh");
            compare(grouped.items[0].title, "services.openssh.enable");
            compare(grouped.items[0].subtitle, "hosts/a.nix:4 · true");
            compare(grouped.items[1].title, "pkgs.sshfs");
            compare(grouped.items[1].subtitle, "environment.systemPackages · hosts/a.nix:9");
            compare(grouped.items[1].open.kind, "source");
            compare(grouped.items[1].open.line, 9);
        }

        function test_sourceGroupIgnoresOlderQueries(): void {
            fakeApp.searchModel.flake_hits = {
                query: "ss",
                total: 1,
                hits: [
                    {
                        file: "/f/a.nix",
                        display: "a.nix",
                        line: 1,
                        kind: "value",
                        path: "",
                        snippet: "ss"
                    }
                ]
            };
            compare(Search.sourceGroup(fakeApp, "ssh"), null);
            compare(Search.sourceGroup(fakeApp, "ss").items.length, 1);
        }

        function test_commandGroupEmptyAttrs(): void {
            fakeApp.packageModel.overview_commands = {
                command: "git",
                attrs: []
            };
            compare(Search.commandGroup(fakeApp, "git"), null);
        }

        function test_functionGroupBuiltin(): void {
            answer(fakeApp.functionModel, [
                {
                    path: "builtins.map",
                    signature: "",
                    summary: "summary",
                    builtin: true
                }
            ], 1);
            let grouped = Search.functionGroup(fakeApp, "map");
            compare(grouped.items[0].title, "builtins.map");
            compare(grouped.items[0].trailing, qsTr("builtin"));
            compare(grouped.items[0].open.kind, "function");
            compare(grouped.items[0].open.path, "builtins.map");
        }

        function test_inputGroupMarksUpdate(): void {
            fakeApp.inputsModel.inputs = [
                {
                    name: "nixpkgs",
                    source: "github:NixOS/nixpkgs",
                    check: {
                        state: "available"
                    }
                }
            ];
            let grouped = Search.inputGroup(fakeApp, "");
            compare(grouped.items.length, 1);
            compare(grouped.items[0].title, "nixpkgs");
            compare(grouped.items[0].trailing, qsTr("update available"));
            compare(grouped.items[0].open.section, "inputs");
        }

        function test_generationGroupRunning(): void {
            fakeApp.generationsModel.generations = [
                {
                    id: 2,
                    date: 1577836800,
                    version: "",
                    kernel: "",
                    running: true
                }
            ];
            let grouped = Search.generationGroup(fakeApp, "");
            compare(grouped.items.length, 1);
            compare(grouped.items[0].title, qsTr("Generation %1").arg(2));
            compare(grouped.items[0].trailing, qsTr("running"));
        }

        function test_historyGroupEarlier(): void {
            fakeApp.generationsModel.history = [
                {
                    saved: 0,
                    changes: ["a", "b", "c", "d"]
                }
            ];
            let grouped = Search.historyGroup(fakeApp, "");
            compare(grouped.items.length, 1);
            compare(grouped.items[0].title, qsTr("Earlier Settings"));
            compare(grouped.items[0].subtitle, "a, b, c");
        }

        function test_groupsHideUnoffered(): void {
            fakeApp.systemModel.capabilities = {
                whole_system: false,
                generations: false,
                images: false,
                rebuild: []
            };
            let groups = Search.groups(fakeApp, "inputs");
            compare(groupByKey(groups, "pages").items[0].open.section, "inputs");
            compare(groupByKey(Search.groups(fakeApp, "generations"), "pages").items.length, 0);
            compare(groupByKey(Search.groups(fakeApp, "rebuild"), "actions").items.length, 0);
            compare(groupByKey(Search.groups(fakeApp, "image"), "actions").items.length, 0);
        }

        function test_aHomeFindsItsOwnOptionsAndNoUsers(): void {
            fakeApp.systemModel.capabilities = {
                generations: true,
                images: false,
                rebuild: ["switch", "build"],
                whole_system: false
            };
            compare(groupByKey(Search.groups(fakeApp, "git"), "options").title, "Home Manager Options");
            verify(!groupByKey(Search.groups(fakeApp, "home"), "pages").items.some(item => item.open.section === "home"));
        }

        function test_groupsOfferCapabilities(): void {
            let actions = groupByKey(Search.groups(fakeApp, "rebuild"), "actions");
            verify(actions.items.some(item => item.open.kind === "rebuild" && item.open.mode === "switch"));
            let imaged = Search.groups(fakeApp, "image");
            verify(groupByKey(imaged, "actions").items.some(item => item.open.images));
            compare(groupByKey(Search.groups(fakeApp, "laptop model"), "actions").items[0].open.section, "actions");
        }

        function test_groupsDarwinTitle(): void {
            fakeApp.systemModel.kind = "darwin";
            let groups = Search.groups(fakeApp, "");
            compare(groupByKey(groups, "options").title, qsTr("nix-darwin Options"));
        }

        function test_groupsHomeSection(): void {
            fakeApp.hasHomeManager = true;
            fakeApp.homeModel.size = 1;
            let groups = Search.groups(fakeApp, "");
            compare(groupByKey(groups, "home").title, qsTr("Home Manager · %1").arg("alice"));
            fakeApp.homeModel.size = 0;
            verify(!Search.groups(fakeApp, "").some(group => group.key === "home"), "a home group without Home Manager options");
        }

        function test_optionGroupEmpty(): void {
            let grouped = Search.optionGroup("options", "T", qsTr("All %1 in X"), fakeApp.optionModel, "q", "option", name => name);
            compare(grouped.items.length, 0);
            compare(grouped.total, 0);
            compare(grouped.more, "");
        }

        function test_packageGroupNotInstalled(): void {
            answer(fakeApp.packageModel, [
                {
                    attr: "vim",
                    description: "editor",
                    installed: false
                }
            ], 1);
            let grouped = Search.packageGroup(fakeApp, "vim");
            compare(grouped.items[0].trailing, "");
        }

        function test_commandGroupTrimsQuery(): void {
            fakeApp.packageModel.overview_commands = {
                command: "git",
                attrs: ["git"]
            };
            let grouped = Search.commandGroup(fakeApp, "  git  ");
            verify(grouped !== null);
            compare(grouped.items[0].open.attr, "git");
        }

        function test_historyGroupReplaced(): void {
            fakeApp.generationsModel.history = [
                {
                    saved: 1577836800,
                    changes: []
                }
            ];
            let grouped = Search.historyGroup(fakeApp, "");
            compare(grouped.items.length, 1);
            verify(grouped.items[0].title.startsWith(qsTr("Replaced")));
            compare(grouped.items[0].subtitle, "");
        }

        function test_generationGroupIdle(): void {
            fakeApp.generationsModel.generations = [
                {
                    id: 3,
                    date: 1577836800,
                    version: "",
                    kernel: "",
                    running: false
                }
            ];
            let grouped = Search.generationGroup(fakeApp, "");
            compare(grouped.items[0].trailing, "");
        }

        function test_groupsEmptyQuery(): void {
            compare(Search.rows(Search.groups(fakeApp, "zzz-no-match")).length, 0);
        }

        name: "OverviewSearchGroupTests"
        when: windowShown
    }
}
