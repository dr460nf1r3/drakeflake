import QtQuick
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/pages/fleet"

Item {
    id: root

    width: 1100
    height: 1000

    // The bootstrap slots of fleetModel. The plan builds the argv in the model's order.
    FakeModel {
        id: fakeFleet

        property bool deploying: false
        property bool loading: false
        property var nodes: []
        property var rollback: ({})
        property var bootstrap: ({})
        property int unsaved: 0
        property string refusal: ""
        property var calls: []
        property var remembers: []
        property string rememberRefusal: ""
        property var remembered: ({})
        // Counted in place, so the plan binding does not depend on it.
        readonly property var asked: ({
                plans: 0
            })

        function bootstrap_sheet(node: string): var {
            return fakeFleet.like("bootstrap_sheet", {
                node: node,
                host: "192.0.2.11",
                user: "root",
                port: 2222,
                disks: fakeFleet.nodes.find(each => each.name === node).disks,
                this_machine: node === "delta",
                flake: "/flake",
                options: Object.assign({
                    phases: ["kexec", "disko", "install", "reboot"],
                    build_on: "auto",
                    hardware_config: "none",
                    copy_host_keys: true,
                    substitute_on_destination: true
                }, fakeFleet.remembered),
                hardware_path: fakeFleet.remembered.hardware_config ? "/flake/hosts/alpha/facter.json" : ""
            });
        }

        // The rows of the node list, which a read of the hive replaces.
        function readHive(disks: var): void {
            fakeFleet.nodes = ["alpha", "beta", "delta"].map(name => ({
                        name: name,
                        disks: disks
                    }));
        }

        function argv(sheet: var): var {
            const options = sheet.options;
            const args = [];
            const phases = options.phases || ["kexec", "disko", "install", "reboot"];
            if (phases.length < 4)
                args.push("--phases", phases.join(","));
            if ((options.build_on || "auto") !== "auto")
                args.push("--build-on", options.build_on);
            if ((options.hardware_config || "none") !== "none") {
                const path = sheet.run.hardware_path || "";
                if (!path.startsWith(sheet.flake + "/"))
                    return null;
                args.push("--generate-hardware-config", options.hardware_config.replace(/_/g, "-"), path);
            }
            if (options.copy_host_keys !== false)
                args.push("--copy-host-keys");
            if (options.debug === true)
                args.push("--debug");
            for (const option of sheet.run.ssh_options || [])
                args.push("--ssh-option", option);
            args.push("--flake", "'.#" + sheet.node + "'", "--target-host", sheet.target.user + "@" + sheet.target.host);
            if (sheet.target.port !== 22)
                args.push("--ssh-port", String(sheet.target.port));
            return args;
        }

        function bootstrap_plan(sheet: var): var {
            fakeFleet.asked.plans += 1;
            if (sheet.node === "delta")
                return fakeFleet.like("bootstrap_plan", {
                    command: "",
                    wipes: false,
                    error: "delta is this machine. DrakeFlake never installs over the system it runs on.",
                    unsaved: fakeFleet.unsaved
                });
            const args = fakeFleet.argv(Object.assign({
                flake: "/flake"
            }, sheet));
            return fakeFleet.like("bootstrap_plan", {
                command: args === null ? "" : "nixos-anywhere " + args.join(" "),
                wipes: (sheet.options.phases || ["disko"]).includes("disko"),
                error: args === null ? "The hardware config must be written inside the flake folder." : "",
                unsaved: fakeFleet.unsaved
            });
        }

        function bootstrap_node(sheet: var, typed: string): string {
            if (typed !== sheet.node)
                return "Type " + sheet.node + " to confirm.";
            fakeFleet.calls = fakeFleet.calls.concat([sheet]);
            return fakeFleet.refusal;
        }

        function remember_bootstrap(sheet: var): string {
            fakeFleet.remembers = fakeFleet.remembers.concat([sheet]);
            return fakeFleet.rememberRefusal;
        }

        function reset(): void {
            fakeFleet.deploying = false;
            fakeFleet.loading = false;
            fakeFleet.readHive(["/dev/vda", "/dev/vdb"]);
            fakeFleet.bootstrap = {};
            fakeFleet.unsaved = 0;
            fakeFleet.refusal = "";
            fakeFleet.calls = [];
            fakeFleet.remembers = [];
            fakeFleet.rememberRefusal = "";
            fakeFleet.remembered = {};
        }

        of: "FleetModel"
        helpers: ["unsaved", "refusal", "calls", "remembers", "rememberRefusal", "remembered", "asked", "readHive", "argv", "reset"]
    }

    Component {
        id: sheetComponent

        BootstrapSheet {
            fleet: fakeFleet
            setupModel: null
        }
    }

    SignalSpy {
        id: refusedSpy

        signalName: "rememberRefused"
    }

    TestCase {
        function init(): void {
            fakeFleet.reset();
        }

        function opened(node: string): var {
            const sheet = createTemporaryObject(sheetComponent, root);
            sheet.show(node);
            tryCompare(sheet, "opened", true);
            return sheet;
        }

        function child(sheet: var, name: string): var {
            return findChild(sheet.contentItem, name);
        }

        function install(sheet: var): var {
            return sheet.customFooterActions.find(each => each.objectName === "bootstrapInstall");
        }

        function type(sheet: var, text: string): void {
            const field = child(sheet, "bootstrapTyped");
            field.text = text;
        }

        function test_theSheetShowsTheTargetTheDisksAndTheCommand(): void {
            const sheet = opened("alpha");

            compare(child(sheet, "bootstrapNode").text, "Node: alpha");
            compare(child(sheet, "bootstrapHost").text, "192.0.2.11");
            compare(child(sheet, "bootstrapUser").text, "root");
            compare(child(sheet, "bootstrapPort").value, 2222);
            verify(child(sheet, "bootstrapWipes").visible);
            verify(child(sheet, "bootstrapWipes").text.includes("/dev/vda, /dev/vdb"));
            compare(child(sheet, "bootstrapCommand").text, "nixos-anywhere --copy-host-keys --flake '.#alpha' --target-host root@192.0.2.11 --ssh-port 2222");
            verify(child(sheet, "bootstrapCommand").readOnly);
        }

        function test_onlyAnotherPortAsksWhetherItIsForwarded(): void {
            const sheet = opened("alpha");
            const box = child(sheet, "bootstrapForwarded");
            tryVerify(() => box.visible);
            box.checked = true;
            box.toggled();
            verify(sheet.sent().target.forwarded);
            sheet.setTarget("port", 22);
            tryVerify(() => !box.visible);
        }

        function test_theButtonSaysThatItErases(): void {
            const sheet = opened("alpha");
            compare(install(sheet).text, "Erase Disks and Install");
            sheet.draft = {
                phases: ["install"]
            };
            compare(install(sheet).text, "Install");
        }

        function test_installWaitsForTheTypedNodeName(): void {
            const sheet = opened("alpha");

            verify(!install(sheet).enabled);
            for (const typed of ["alph", "Alpha", "alpha ", "beta"]) {
                type(sheet, typed);
                verify(!install(sheet).enabled, typed);
            }

            type(sheet, "alpha");
            verify(install(sheet).enabled);
            install(sheet).trigger();
            compare(fakeFleet.calls.length, 1);
            compare(fakeFleet.calls[0].target.port, 2222);
            tryCompare(sheet, "opened", false);
        }

        function test_aRefusalKeepsTheSheetOpen(): void {
            fakeFleet.refusal = "Another fleet operation is still running.";
            const sheet = opened("alpha");

            type(sheet, "alpha");
            install(sheet).trigger();

            verify(sheet.opened);
            compare(child(sheet, "bootstrapProblem").problem, "Another fleet operation is still running.");
        }

        function test_thisMachineHasNoCommandAndNoInstall(): void {
            const sheet = opened("delta");

            type(sheet, "delta");
            compare(child(sheet, "bootstrapCommand").text, "");
            verify(child(sheet, "bootstrapProblem").problem.includes("is this machine"));
            verify(!install(sheet).enabled);
        }

        function test_aHardwareConfigOutsideTheFlakeIsRefused(): void {
            const sheet = opened("alpha");

            findChild(sheet.contentItem, "bootstrapHardware").picked("nixos_facter");
            verify(child(sheet, "bootstrapHardwarePath").visible);
            child(sheet, "bootstrapHardwarePath").textEdited("/srv/facter.json");
            type(sheet, "alpha");

            compare(child(sheet, "bootstrapCommand").text, "");
            compare(child(sheet, "bootstrapProblem").problem, "The hardware config must be written inside the flake folder.");
            verify(!install(sheet).enabled);

            child(sheet, "bootstrapHardwarePath").textEdited("/flake/hosts/alpha/facter.json");
            compare(child(sheet, "bootstrapCommand").text, "nixos-anywhere --generate-hardware-config nixos-facter /flake/hosts/alpha/facter.json --copy-host-keys --flake '.#alpha' --target-host root@192.0.2.11 --ssh-port 2222");
            verify(install(sheet).enabled);
        }

        function test_theHardwarePathComesBackWithItsChoice(): void {
            fakeFleet.remembered = {
                hardware_config: "nixos_facter"
            };
            const sheet = opened("alpha");
            const command = child(sheet, "bootstrapCommand").text;
            verify(command.includes("/flake/hosts/alpha/facter.json"), command);

            child(sheet, "bootstrapHardware").picked("none");
            child(sheet, "bootstrapKexec").textEdited("");
            child(sheet, "bootstrapHardware").picked("nixos_facter");

            compare(child(sheet, "bootstrapHardwarePath").text, "/flake/hosts/alpha/facter.json");
            compare(child(sheet, "bootstrapCommand").text, command);
        }

        function test_eachOptionShowsInTheCommand(): void {
            const sheet = opened("alpha");

            child(sheet, "bootstrapPhase_reboot").checked = false;
            child(sheet, "bootstrapPhase_reboot").toggled();
            findChild(sheet.contentItem, "bootstrapBuildOn").picked("remote");
            child(sheet, "bootstrap_debug").checked = true;
            child(sheet, "bootstrap_debug").toggled();
            child(sheet, "bootstrap_copy_host_keys").checked = false;
            child(sheet, "bootstrap_copy_host_keys").toggled();
            child(sheet, "bootstrapSshAdd").clicked();
            child(sheet, "bootstrapSsh_0").text = "ConnectTimeout=10";
            child(sheet, "bootstrapSsh_0").textEdited();

            compare(child(sheet, "bootstrapCommand").text, "nixos-anywhere --phases kexec,disko,install --build-on remote --debug --ssh-option ConnectTimeout=10 --flake '.#alpha' --target-host root@192.0.2.11 --ssh-port 2222");
        }

        function test_theWarningNamesEveryDiskAndFollowsTheDiskoBox(): void {
            const sheet = opened("alpha");
            const warning = child(sheet, "bootstrapWipes");

            verify(warning.visible);
            verify(warning.height > 0, "the warning has no height");
            compare(warning.type, Kirigami.MessageType.Error);
            verify(warning.text.includes("All data on them is destroyed: /dev/vda, /dev/vdb"), warning.text);
            verify(child(sheet, "bootstrapConfirmLabel").text.includes("lose all data"));

            child(sheet, "bootstrapPhase_disko").checked = false;
            child(sheet, "bootstrapPhase_disko").toggled();

            verify(warning.visible);
            compare(warning.type, Kirigami.MessageType.Information);
            verify(warning.text.includes("not partitioned or formatted: /dev/vda, /dev/vdb"), warning.text);
            compare(child(sheet, "bootstrapConfirmLabel").text, "Type alpha to confirm:");

            child(sheet, "bootstrapPhase_disko").checked = true;
            child(sheet, "bootstrapPhase_disko").toggled();
            compare(warning.type, Kirigami.MessageType.Error);
        }

        function test_otherDisksAfterAReadNeedANewConfirmation(): void {
            const sheet = opened("alpha");
            child(sheet, "bootstrapHost").text = "192.0.2.99";
            child(sheet, "bootstrapHost").textEdited();
            type(sheet, "alpha");

            fakeFleet.readHive(["/dev/vda", "/dev/vdb"]);
            compare(child(sheet, "bootstrapTyped").text, "alpha", "a read that found the same disks dropped the name");

            fakeFleet.readHive(["/dev/nvme0n1"]);
            verify(child(sheet, "bootstrapWipes").text.includes("destroyed: /dev/nvme0n1<"), child(sheet, "bootstrapWipes").text);
            compare(child(sheet, "bootstrapTyped").text, "");
            verify(!install(sheet).enabled);
            compare(child(sheet, "bootstrapHost").text, "192.0.2.99");
        }

        function test_theInstallWaitsWhileTheHiveIsRead(): void {
            const sheet = opened("alpha");
            type(sheet, "alpha");
            verify(install(sheet).enabled);

            fakeFleet.loading = true;
            verify(!install(sheet).enabled);
            fakeFleet.loading = false;
            verify(install(sheet).enabled);
        }

        function test_theCommandFollowsAReadOfTheHive(): void {
            const sheet = opened("alpha");
            const plans = fakeFleet.asked.plans;

            fakeFleet.loading = true;
            fakeFleet.loading = false;

            verify(fakeFleet.asked.plans > plans, "the sheet kept the plan of the old node list");
        }

        function test_unsavedChangesBlockTheInstall(): void {
            fakeFleet.unsaved = 1;
            const sheet = opened("alpha");

            type(sheet, "alpha");
            verify(child(sheet, "bootstrapUnsaved").visible);
            verify(!install(sheet).enabled);
        }

        function test_closingAfterAnEditRemembersTheOptions(): void {
            const sheet = opened("alpha");

            child(sheet, "bootstrap_debug").checked = true;
            child(sheet, "bootstrap_debug").toggled();
            sheet.close();

            tryCompare(fakeFleet.remembers, "length", 1);
            compare(fakeFleet.remembers[0].options.debug, true);
            compare(fakeFleet.calls.length, 0);
        }

        function test_optionsThatCannotBeSavedSaySo(): void {
            fakeFleet.rememberRefusal = "Choose at least one phase.";
            const sheet = opened("alpha");
            refusedSpy.target = sheet;
            refusedSpy.clear();

            child(sheet, "bootstrap_debug").checked = true;
            child(sheet, "bootstrap_debug").toggled();
            sheet.close();

            tryCompare(refusedSpy, "count", 1);
            compare(refusedSpy.signalArguments[0][0], "Choose at least one phase.");
        }

        function test_eachPathButtonNamesItsPath(): void {
            const sheet = opened("alpha");
            const names = ["bootstrapExtraFilesChoose", "bootstrapHardwarePathChoose"].map(name => child(sheet, name)).filter(button => !!button).map(button => button.Accessible.name);

            verify(names.length > 0);
            verify(names.every(name => name.startsWith("Choose: ") && name.length > 8), names.join());
        }

        function test_rememberedOptionsComeBack(): void {
            fakeFleet.remembered = {
                hardware_config: "nixos_facter",
                debug: true
            };
            const sheet = opened("alpha");

            verify(child(sheet, "bootstrap_debug").checked);
            compare(child(sheet, "bootstrapHardwarePath").text, "/flake/hosts/alpha/facter.json");
        }

        name: "BootstrapSheet"
        when: windowShown
    }
}
