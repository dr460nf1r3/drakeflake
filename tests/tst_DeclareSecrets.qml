import QtQuick
import QtTest

import "../src/qml/pages/optiondetails"
import "../src/qml/pages/secrets"

Item {
    id: root

    width: 800
    height: 700

    FakeModel {
        id: fakeSecrets

        property var host: ({})
        property bool reading: false
        property string declared_error: ""
        property string refuse: ""
        property var request: null
        property var used: []
        property var names: ["wifi/home"]
        property int loads: 0

        function load(): void {
            fakeSecrets.loads++;
            fakeSecrets.reading = true;
        }

        function declare(request: var): string {
            fakeSecrets.request = request;
            return fakeSecrets.refuse;
        }

        function usable(): var {
            return fakeSecrets.like("usable", fakeSecrets.names);
        }

        function takes(name: string): bool {
            return name.endsWith("File");
        }

        function use_secret(name: string, option: string, type: string): string {
            fakeSecrets.used = [name, option, type];
            return fakeSecrets.refuse;
        }

        of: "SecretsModel"
        helpers: ["refuse", "request", "used", "names", "loads"]
    }

    FakeApp {
        id: fakeApp

        secretsModel: fakeSecrets

        changeModel: FakeModel {
            property int revision: 0

            of: "ChangeModel"
        }
        optionModel: FakeModel {
            function file_options(): var {
                return like("file_options", [
                    {
                        name: "services.x.passwordFile",
                        type: "absolute path"
                    }
                ]);
            }

            of: "OptionModel"
        }
    }

    Component {
        id: declareComponent

        DeclareSheet {
            secrets: fakeSecrets
        }
    }

    Component {
        id: useComponent

        UseSecretSheet {
            app: fakeApp
        }
    }

    Component {
        id: actionComponent

        SecretAction {
            app: fakeApp
            info: ({
                    name: "services.x.passwordFile",
                    type: "absolute path"
                })
            editable: true
        }
    }

    SignalSpy {
        id: spy

        signalName: "staged"
    }

    TestCase {
        readonly property var file: ({
                file: "/flake/secrets/a.yaml",
                name: "secrets/a.yaml"
            })

        function init(): void {
            fakeSecrets.host = host(true);
            fakeSecrets.reading = false;
            fakeSecrets.refuse = "";
            fakeSecrets.request = null;
            fakeSecrets.names = ["wifi/home"];
            fakeSecrets.loads = 0;
            spy.clear();
        }

        function host(known: bool): var {
            return {
                known: known,
                whole_system: true,
                agenix: false,
                scopes: [null, "alice"],
                users: ["alice", "root"],
                groups: ["wheel"],
                units: ["nginx.service", "sshd.service"],
                passwords: ["users.users.alice.hashedPasswordFile"]
            };
        }

        function made(component: Component): var {
            const sheet = createTemporaryObject(component, root);
            verify(sheet !== null);
            spy.target = sheet;
            return sheet;
        }

        function part(sheet: var, name: string): var {
            return findChild(sheet.contentItem, name);
        }

        function test_aHomeOnItsOwnHasNoOwner(): void {
            fakeSecrets.host = Object.assign(host(true), {
                whole_system: false,
                scopes: [null]
            });
            const sheet = made(declareComponent);
            sheet.show(file, ["wifi/home"]);
            tryCompare(sheet, "opened", true);

            for (const name of ["declareScope", "declareOwner", "declareGroup"])
                verify(!part(sheet, name).visible, name);

            verify(!part(sheet, "declarePath").placeholderText.startsWith("/run"));
            sheet.submit();
            compare(fakeSecrets.request.user, null);
        }

        function test_whatIsPickedIsSent(): void {
            const sheet = made(declareComponent);
            sheet.show(file, ["wifi/home"]);
            tryCompare(sheet, "opened", true);
            part(sheet, "declareName").text = "wifi";
            part(sheet, "declareOwner").picked("alice");
            part(sheet, "declareUnit").picked("nginx.service");
            compare(part(sheet, "declareUnit").options.length, 1);
            part(sheet, "declareMode").text = " 0440 ";
            sheet.submit();
            compare(fakeSecrets.request, {
                file: "/flake/secrets/a.yaml",
                user: null,
                keys: ["wifi/home"],
                name: "wifi",
                owner: "alice",
                group: "",
                mode: "0440",
                path: "",
                units: ["nginx.service"]
            });
            compare(spy.signalArguments[0][0], 1);
            tryCompare(sheet, "visible", false);
        }

        function test_homeManagerHasNoOwner(): void {
            const sheet = made(declareComponent);
            sheet.show(file, ["wifi"]);
            tryCompare(sheet, "opened", true);
            sheet.owner = "alice";
            part(sheet, "declareScope").picked("alice");
            verify(!part(sheet, "declareOwner").visible);
            verify(!part(sheet, "declareUnit").visible);
            sheet.submit();
            compare(fakeSecrets.request.user, "alice");
            compare(fakeSecrets.request.owner, "");
        }

        function test_severalKeysKeepTheirNames(): void {
            const sheet = made(declareComponent);
            sheet.show(file, ["a", "b"]);
            tryCompare(sheet, "opened", true);
            verify(!part(sheet, "declareName").visible);
            verify(!part(sheet, "declarePath").visible);
            sheet.submit();
            compare(spy.signalArguments[0][0], 2);
        }

        function test_aRefusalStaysOnTheScreen(): void {
            const sheet = made(declareComponent);
            sheet.show(file, ["a"]);
            tryCompare(sheet, "opened", true);
            fakeSecrets.refuse = "<b>no</b>";
            sheet.submit();
            verify(sheet.visible);
            compare(spy.count, 0);
            verify(part(sheet, "declareProblem").text.includes("&lt;b&gt;"));
        }

        function test_aPasswordNeedsAHash(): void {
            const sheet = made(useComponent);
            sheet.showSecret("alice");
            tryCompare(sheet, "opened", true);
            verify(!sheet.complete);
            const picker = part(sheet, "usePicker");
            compare(picker.options.length, 2);
            picker.picked("services.x.passwordFile");
            verify(part(sheet, "useOwner").visible);
            verify(!part(sheet, "usePassword").visible);
            picker.picked("users.users.alice.hashedPasswordFile");
            verify(part(sheet, "usePassword").visible);
            sheet.submit();
            compare(fakeSecrets.used, ["alice", "users.users.alice.hashedPasswordFile", "null or string"]);
            compare(spy.count, 1);
        }

        function test_anOptionAsksForTheSecretAndReadsThemFirst(): void {
            fakeSecrets.host = host(false);
            fakeSecrets.names = [];
            const button = createTemporaryObject(actionComponent, root);
            verify(button.visible);
            button.clicked();
            const sheet = findChild(button, "useSecretSheet");
            tryCompare(sheet, "opened", true);
            compare(fakeSecrets.loads, 1);
            verify(part(sheet, "useReading").visible);
            fakeSecrets.reading = false;
            verify(part(sheet, "useNothing").visible);
            fakeSecrets.names = ["wifi/home"];
            fakeSecrets.host = host(true);
            part(sheet, "usePicker").picked("wifi/home");
            sheet.submit();
            compare(fakeSecrets.used, ["wifi/home", "services.x.passwordFile", "absolute path"]);
            button.info = {
                name: "services.x.enable",
                type: "boolean"
            };
            verify(!button.visible);
        }

        name: "DeclareSecrets"
        when: windowShown
    }
}
