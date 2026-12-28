import QtQuick
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/pages"
import "../src/qml/pages/setup/steps.js" as Steps

Item {
    id: root

    width: 1000
    height: 900

    FakeModel {
        id: fakeSystem

        property string host: "alpha"
        property string kind: "nixos"
        property var hosts: []
        property string flake: "/flakes/alpha"
        property string managed_path: "/flakes/alpha/drakeflake.nix"
        property string managed_setting: ""
        property bool target_ready: true
        property string target_error: ""
        property string refusal: ""
        property var asked: []
        property string askedKind: ""
        property var capabilities: fakeSystem.like("capabilities", {
            default_flake: "/etc/nixos",
            platform: "nixos",
            whole_system: true
        })

        function retarget(flake: string, host: string, managed: string, kind: string): string {
            fakeSystem.asked = [flake, host, managed];
            fakeSystem.askedKind = kind;
            if (fakeSystem.refusal === "") {
                fakeSystem.flake = flake;
                fakeSystem.managed_setting = managed;
                fakeSystem.target_error = "";
            }
            return fakeSystem.refusal;
        }

        of: "SystemModel"
        helpers: ["refusal", "asked", "askedKind"]
    }

    FakeModel {
        id: fakeSetup

        property var flake_candidates: fakeSetup.like("flake_candidates", ["/etc/nixos"])
        property bool flake_scanning: false
        property bool needs_setup: false
        property string import_status: ""
        property string import_error: ""
        property var picked: null

        signal state_changed

        function flake_root(path: string): string {
            return path;
        }

        function effective_folder(folder: string, root: string): string {
            return folder || root;
        }

        function folder_exists(path: string): bool {
            return true;
        }

        function folder_in_flake(folder: string, flake: string): bool {
            return folder.startsWith(flake);
        }

        function scan_flakes(): void {
        }

        function import_line(): string {
            return fakeSystem.target_ready ? "imports = [ ./drakeflake.nix ];" : "";
        }

        of: "SetupModel"
    }

    FakeApp {
        id: fakeApp

        systemModel: fakeSystem
        setupModel: fakeSetup

        settingsModel: FakeModel {
            property string layout_mode: "area-module"
            property string layout_rules: ""
            property bool auto_commit: true
            property var tray_settings: ({})

            function set_layout(mode: string, rules: string): string {
                return "";
            }

            function set_auto_commit(on: bool): void {
            }

            function set_tray_report(name: string, on: bool): void {
            }

            of: "SettingsModel"
        }
    }

    Component {
        id: pageComponent

        SetupPage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    TestCase {
        function init(): void {
            fakeSetup.needs_setup = false;
            fakeSystem.host = "alpha";
            fakeSystem.flake = "/flakes/alpha";
            fakeSystem.managed_setting = "";
            fakeSystem.managed_path = "/flakes/alpha/drakeflake.nix";
            fakeSystem.target_ready = true;
            fakeSystem.target_error = "";
            fakeSystem.refusal = "";
            fakeSystem.asked = [];
        }

        function openAt(step: int): var {
            const page = createTemporaryObject(pageComponent, root);
            verify(page !== null);
            page.step = step;
            return page;
        }

        function examples(item: var): var {
            const found = item.objectName === "layoutExample" ? [item.text] : [];
            return Array.from(item.children).reduce((all, child) => all.concat(examples(child)), found);
        }

        function test_startsWithTheLoadedSystemAndKeepsItsOutput_data(): var {
            return [
                {
                    tag: "folder",
                    setting: "/flakes/alpha/modules/",
                    path: "/flakes/alpha/modules/default.nix",
                    folder: "/flakes/alpha/modules"
                },
                {
                    tag: "file",
                    setting: "/flakes/alpha/modules/web.nix",
                    path: "/flakes/alpha/modules/web.nix",
                    folder: "/flakes/alpha/modules"
                },
                {
                    tag: "default",
                    setting: "",
                    path: "/flakes/alpha/drakeflake.nix",
                    folder: ""
                }
            ];
        }

        function test_startsWithTheLoadedSystemAndKeepsItsOutput(data: var): void {
            fakeSystem.managed_setting = data.setting;
            fakeSystem.managed_path = data.path;
            const page = openAt(Steps.system);
            compare(page.flakePath, "/flakes/alpha");
            compare(page.folder, data.folder);
            page.loadFlake();
            verify(page.canContinue);
            page.useSystem();
            compare(fakeSystem.asked, ["/flakes/alpha", "alpha", data.setting]);
            compare(page.step, Steps.importing);
        }

        function test_aChosenFolderReplacesTheOutput(): void {
            fakeSystem.managed_setting = "/flakes/alpha/modules/web.nix";
            fakeSystem.managed_path = "/flakes/alpha/modules/web.nix";
            const page = openAt(Steps.system);
            page.loadFlake();
            page.chooseFolder("/flakes/alpha/parts");
            page.useSystem();
            compare(fakeSystem.asked[2], "/flakes/alpha/parts/");
        }

        function test_theContentIsCenteredAndAsWideAsTheOverview(): void {
            root.width = 2000;
            const page = openAt(Steps.requirements);
            const content = findChild(page, "setupContent");
            waitForRendering(page);
            const left = content.mapToItem(page, 0, 0).x;
            compare(content.width, Kirigami.Units.gridUnit * 46);
            verify(Math.abs(left - (page.width - left - content.width)) <= Kirigami.Units.gridUnit * 2, "not centered at " + left);
            root.width = 1000;
        }

        function test_theFirstStartOffersTheFoundFlake(): void {
            fakeSetup.needs_setup = true;
            compare(openAt(Steps.system).flakePath, "/etc/nixos");
        }

        function test_aFailedFlakeCanBeLoadedAgain(): void {
            fakeSystem.target_ready = false;
            const page = openAt(Steps.system);
            page.flakePath = "/flakes/beta";
            page.loadFlake();
            compare(fakeSystem.asked, ["/flakes/beta", "", ""]);
            fakeSystem.asked = [];
            verify(!page.canUseFlake);
            fakeSystem.host = "beta";
            fakeSystem.target_error = "syntax error";
            verify(page.canUseFlake);
            page.loadFlake();
            compare(fakeSystem.asked, ["/flakes/beta", "beta", ""]);
        }

        function test_aRefusedFolderStaysOnTheStep(): void {
            const page = openAt(Steps.system);
            page.loadFlake();
            fakeSystem.refusal = "not allowed";
            page.useSystem();
            compare(page.folderError, "not allowed");
            compare(page.step, Steps.system);
        }

        function test_theExamplesNameTheFilesOfTheFolder(): void {
            const page = openAt(Steps.system);
            page.loadFlake();
            compare(examples(page)[1], "drakeflake.nix + drakeflake/services.nix, drakeflake/networking.nix");
            page.chooseFolder("/flakes/alpha/modules");
            compare(examples(page), ["default.nix + services/openssh.nix, networking/firewall.nix", "default.nix + services.nix, networking.nix", "drakeflake.nix"]);
        }

        function test_aHomeIsMarkedAndGetsItsOwnImportText(): void {
            const before = fakeSystem.capabilities;
            fakeSystem.hosts = [
                {
                    name: "alpha",
                    kind: "nixos"
                },
                {
                    name: "alice@alpha",
                    kind: "home"
                }
            ];
            const page = openAt(Steps.system);
            compare(findChild(page, "setupHost").options.map(option => option.label), ["alpha", "alice@alpha (Home Manager)"]);

            page.step = Steps.importing;
            verify(findChild(page, "importHint").text.includes("configuration.nix"));
            fakeSystem.capabilities = {
                default_flake: "/etc/nixos",
                platform: "nixos",
                whole_system: false
            };
            verify(findChild(page, "importHint").text.includes("homeManagerConfiguration"));
            fakeSystem.capabilities = before;
            fakeSystem.hosts = [];
        }

        function test_theImportLineStaysWhileTheSystemLoadsAgain(): void {
            const page = openAt(Steps.importing);
            const line = findChild(page, "importLine");
            compare(line.text, "imports = [ ./drakeflake.nix ];");

            fakeSystem.target_ready = false;
            fakeSetup.import_status = "imported";
            compare(line.text, "imports = [ ./drakeflake.nix ];");

            fakeSystem.target_ready = true;
            fakeSetup.import_status = "";
        }

        name: "SetupPageTests"
        when: windowShown
    }
}
