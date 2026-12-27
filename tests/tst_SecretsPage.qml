import QtQuick
import QtTest

import "../src/qml/pages"

Item {
    id: root

    property var opened: []

    width: 800
    height: 600

    FakeModel {
        id: fakeSecrets

        property int loads: 0
        property bool ready: true
        property bool reading: false
        property bool has_rules: true
        property string declared_error: ""
        property string error: ""
        property var edited: []
        property var updated: []
        property string tracked: ""
        property string created: ""
        property var elsewhere: []
        property var rows: []
        property var host: ({})
        property string removed: ""

        function load(): void {
            fakeSecrets.loads++;
        }

        function refresh_files(): void {
        }

        function dismiss_error(): void {
            fakeSecrets.error = "";
        }

        function search(query: string): var {
            return fakeSecrets.like("search", {
                rows: fakeSecrets.rows.filter(row => row.name.includes(query)),
                elsewhere: fakeSecrets.elsewhere
            });
        }

        function remove(user: string, name: string): string {
            fakeSecrets.removed = user + "/" + name;
            return "";
        }

        function edit(files: var): void {
            fakeSecrets.edited = files;
        }

        function update_keys(files: var): void {
            fakeSecrets.updated = files;
        }

        function add_to_git(file: string): void {
            fakeSecrets.tracked = file;
        }

        function create(name: string): string {
            fakeSecrets.created = name;
            return name.startsWith("..") ? "not inside" : "";
        }

        of: "SecretsModel"
        helpers: ["loads", "edited", "updated", "tracked", "created", "elsewhere", "rows", "removed"]
    }

    FakeApp {
        id: fakeApp

        readonly property var sectionPages: ({
                inputs: {
                    add: reference => root.opened.push(reference)
                }
            })

        function showSection(name: string): void {
            root.opened = [name];
        }

        secretsModel: fakeSecrets

        systemModel: FakeModel {
            property bool running: false
            property bool target_ready: true
            property string target_error: ""

            of: "SystemModel"
        }
        changeModel: FakeModel {
            property int revision: 0

            of: "ChangeModel"
        }
    }

    Component {
        id: pageComponent

        SecretsPage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    Component {
        id: fieldComponent

        TextInput {
        }
    }

    TestCase {
        property var page: null

        function init(): void {
            fakeSecrets.has_rules = true;
            fakeSecrets.edited = [];
            fakeSecrets.elsewhere = [];
            fakeSecrets.host = host([null], false);
            fakeSecrets.rows = [file("a.yaml", false), file("b.yaml", true)];
            page = createTemporaryObject(pageComponent, root);
            verify(page !== null);
            tryVerify(() => rowAt(1) !== null);
        }

        function host(scopes: var, agenix: bool): var {
            return {
                known: true,
                whole_system: true,
                agenix: agenix,
                scopes: scopes,
                users: ["root"],
                groups: [],
                units: [],
                passwords: []
            };
        }

        function open(changes: var): Item {
            fakeSecrets.rows = [Object.assign(file("a.yaml", false), changes)];
            page.openFile = "/flake/a.yaml";
            tryVerify(() => rowAt(0) !== null && findChild(rowAt(0), "unusedKeys") !== null);
            return rowAt(0);
        }

        function file(name: string, untracked: bool): var {
            return {
                file: "/flake/" + name,
                name: name,
                format: "yaml",
                keys: ["wifi"],
                recipients: ["age1" + "x".repeat(2000), "age1y"],
                modified: "",
                untracked: untracked,
                missing: untracked ? 1 : 0,
                unused: [],
                has_keys: true,
                whole_unused: false,
                secrets: [
                    {
                        name: "wifi",
                        user: null,
                        key: "wifi",
                        path: "/run/secrets/wifi",
                        access: "alice:users 0440",
                        staged: false,
                        managed: false,
                        missing: untracked
                    }
                ]
            };
        }

        function rowAt(index: int): var {
            return findChild(page, "secretList").itemAtIndex(index);
        }

        function test_severalFilesAreEditedTogether(): void {
            verify(!page.actions[0].visible);
            mouseClick(findChild(rowAt(0), "pickFile"));
            mouseClick(findChild(rowAt(1), "pickFile"));
            verify(page.actions[0].visible);
            page.actions[0].trigger();
            compare(fakeSecrets.edited, ["/flake/a.yaml", "/flake/b.yaml"]);
            compare(page.openFile, "");
        }

        function test_aFileThatIsFilteredOutIsNotEdited(): void {
            page.pick("/flake/a.yaml", true);
            page.pick("/flake/b.yaml", true);
            page.query = "b.y";
            compare(page.chosen, ["/flake/b.yaml"]);
        }

        function test_theButtonsOfARowMeanThatFile(): void {
            findChild(rowAt(1), "editFile").clicked();
            compare(fakeSecrets.edited, ["/flake/b.yaml"]);
            page.openFile = "/flake/b.yaml";
            tryVerify(() => findChild(rowAt(1), "updateKeys") !== null);
            findChild(rowAt(1), "updateKeys").clicked();
            compare(fakeSecrets.updated, ["/flake/b.yaml"]);
            findChild(rowAt(1), "trackFile").clicked();
            compare(fakeSecrets.tracked, "/flake/b.yaml");
            verify(findChild(rowAt(1), "missingKey").visible);
            compare(findChild(rowAt(1), "missingTag").text, "1 key missing");
        }

        function test_aLongRecipientStaysOnOneLineAndCanBeCopied(): void {
            const row = open({});
            const recipient = findChild(row, "recipient");
            tryVerify(() => recipient.truncated, 1000, recipient.width + " of " + row.width);
            compare(recipient.lineCount, 1);
            const copy = findChild(row, "copyRecipient");
            tryVerify(() => copy.mapToItem(row, copy.width, 0).x <= row.width, 1000, "the button ends at " + copy.mapToItem(row, copy.width, 0).x);
            findChild(row, "copyRecipient").clicked();
            const field = createTemporaryObject(fieldComponent, root);
            field.paste();
            compare(field.text, fakeSecrets.rows[0].recipients[0]);
        }

        function test_aSecretShowsWhoCanReadIt(): void {
            compare(findChild(open({}), "secretAccess").text, "alice:users 0440");
        }

        function test_aClosedRowSaysThatASecretIsNotApplied(): void {
            verify(!findChild(rowAt(0), "stagedTag").visible);
            const staged = file("a.yaml", false);
            staged.secrets[0].staged = true;
            fakeSecrets.rows = [staged];
            tryVerify(() => rowAt(0) !== null && findChild(rowAt(0), "stagedTag").visible);
        }

        function test_declaringFromAFileOutsideGitWarns(): void {
            page.declareDialog.show(fakeSecrets.rows[0], ["wifi"]);
            const warning = findChild(page.declareDialog.contentItem, "declareUntracked");
            verify(!warning.visible);
            page.declareDialog.show(fakeSecrets.rows[1], ["wifi"]);
            tryVerify(() => warning.visible);
        }

        function test_anotherTargetLoadsAgain(): void {
            wait(0);
            const system = fakeApp.systemModel;
            const loads = fakeSecrets.loads;
            system.target_ready = false;
            wait(0);
            compare(fakeSecrets.loads, loads);
            system.target_ready = true;
            tryCompare(fakeSecrets, "loads", loads + 1);

            system.target_ready = false;
            page.visible = false;
            system.target_ready = true;
            wait(0);
            compare(fakeSecrets.loads, loads + 1);
            page.visible = true;
            compare(fakeSecrets.loads, loads + 2);
        }

        function test_aNewFileNeedsRules(): void {
            verify(page.actions[1].enabled);
            fakeSecrets.has_rules = false;
            verify(!page.actions[1].enabled);
        }

        function test_newRecipientsNeedRules(): void {
            page.openFile = "/flake/a.yaml";
            tryVerify(() => findChild(rowAt(0), "updateKeys") !== null);
            verify(findChild(rowAt(0), "updateKeys").enabled);
            verify(!findChild(rowAt(0), "rulesMissing").visible);
            fakeSecrets.has_rules = false;
            verify(!findChild(rowAt(0), "updateKeys").enabled);
            verify(findChild(rowAt(0), "rulesMissing").visible);
        }

        function test_aRefusedNameKeepsTheDialogOpen(): void {
            page.actions[1].trigger();
            const sheet = findChild(page, "newSecretSheet");
            tryCompare(sheet, "opened", true);
            const field = findChild(sheet.contentItem, "newSecretField");
            sheet.submit();
            compare(fakeSecrets.created, "", "a folder alone was sent");
            field.text = "../up.yaml";
            sheet.submit();
            verify(sheet.visible);
            compare(sheet.problem, "not inside");
            field.text = "secrets/new.yaml";
            sheet.submit();
            compare(fakeSecrets.created, "secrets/new.yaml");
            tryCompare(sheet, "visible", false);
        }

        function test_unusedKeysAreDeclaredAloneOrTogether(): void {
            const row = open({
                unused: ["old", "wifi/home"]
            });
            const sheet = findChild(page, "declareSheet");
            findChild(row, "declareKey").clicked();
            compare(sheet.keys, ["old"]);
            tryCompare(sheet, "opened", true);
            sheet.close();
            findChild(row, "declareAll").clicked();
            compare(sheet.keys, ["old", "wifi/home"]);
            sheet.close();
        }

        function test_aFileWithoutKeysIsDeclaredWhole(): void {
            const row = open({
                format: "binary",
                keys: [],
                has_keys: false,
                whole_unused: true,
                secrets: []
            });
            verify(findChild(row, "unusedKeys").visible);
            findChild(row, "declareAll").clicked();
            const sheet = findChild(page, "declareSheet");
            compare(sheet.keys, []);
            compare(findChild(sheet.contentItem, "declareName").text, "a");
            sheet.close();
        }

        function test_onlyWhatDrakeFlakeWroteIsRemoved(): void {
            verify(!findChild(open({}), "removeSecret").visible);
            const row = open({
                secrets: [
                    {
                        name: "wifi",
                        user: "alice",
                        key: "wifi",
                        path: "",
                        missing: false,
                        staged: true,
                        managed: true
                    }
                ]
            });
            tryVerify(() => findChild(row, "stagedSecret").visible);
            verify(!findChild(row, "useSecretIn").visible);
            findChild(row, "removeSecret").clicked();
            compare(fakeSecrets.removed, "alice/wifi");
        }

        function test_aSecretOfAHomeOnItsOwnIsForNoSystemOption(): void {
            const row = open({});
            verify(findChild(row, "useSecretIn").visible);
            fakeSecrets.host = Object.assign(host([null], false), {
                whole_system: false
            });
            verify(!findChild(row, "useSecretIn").visible);
        }

        function test_withoutTheModuleNothingIsDeclared(): void {
            fakeSecrets.host = host([], true);
            const note = findChild(page, "secretsUnsupported");
            verify(note.visible);
            verify(note.text.includes("agenix"));
            verify(!note.actions[0].visible);
            verify(!findChild(open({
                unused: ["old"]
            }), "declareKey").visible);
            fakeSecrets.host = host([], false);
            verify(note.text.includes("sops-nix"));

            note.actions[0].trigger();
            compare(root.opened, ["inputs", "github:Mic92/sops-nix"]);
        }

        function test_namesFromTheFlakeAreEscaped(): void {
            fakeSecrets.elsewhere = [
                {
                    name: "<b>x</b>",
                    user: null,
                    plain: true
                }
            ];
            page.query = "a";
            const note = findChild(page, "secretsElsewhere");
            verify(note.visible);
            verify(note.text.includes("&lt;b&gt;"));
        }

        name: "SecretsPage"
        when: windowShown
    }
}
