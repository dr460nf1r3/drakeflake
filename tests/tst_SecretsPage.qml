import QtQuick
import QtTest

import "../src/qml/pages"

Item {
    id: root

    width: 800
    height: 600

    QtObject {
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

        function load(): void {
            fakeSecrets.loads++;
        }

        function refresh_files(): void {
        }

        function dismiss_error(): void {
            fakeSecrets.error = "";
        }

        function search(query: string): var {
            return {
                rows: fakeSecrets.rows.filter(row => row.name.includes(query)),
                elsewhere: fakeSecrets.elsewhere
            };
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
    }

    QtObject {
        id: fakeApp

        readonly property var secretsModel: fakeSecrets
        readonly property QtObject systemModel: QtObject {
            property bool target_ready: true
            property string target_error: ""
        }
        readonly property bool vibrancy: false
    }

    Component {
        id: pageComponent

        SecretsPage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    TestCase {
        property var page: null

        function init(): void {
            fakeSecrets.has_rules = true;
            fakeSecrets.edited = [];
            fakeSecrets.elsewhere = [];
            fakeSecrets.rows = [file("a.yaml", false), file("b.yaml", true)];
            page = createTemporaryObject(pageComponent, root);
            verify(page !== null);
            tryVerify(() => rowAt(1) !== null);
        }

        function file(name: string, untracked: bool): var {
            return {
                file: "/flake/" + name,
                name: name,
                format: "yaml",
                keys: ["wifi"],
                recipients: ["age1x"],
                modified: "",
                untracked: untracked,
                missing: untracked ? 1 : 0,
                unused: [],
                secrets: [
                    {
                        name: "wifi",
                        user: null,
                        key: "wifi",
                        path: "/run/secrets/wifi",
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
