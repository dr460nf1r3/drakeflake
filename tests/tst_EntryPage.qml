import QtQuick
import QtQuick.Controls as Controls
import QtTest

import "../src/qml/pages/entries"
import "../src/qml/pages/entries/form.js" as Form

Item {
    id: root

    function applicationWindow(): var {
        return {
            overlay: root.Controls.Overlay.overlay
        };
    }

    width: 900
    height: 1200

    Component {
        id: appComponent

        FakeEntries {
        }
    }

    Component {
        id: pageComponent

        EntryPage {
            options: app.optionModel
            parentName: "users.users"
            anchors.fill: parent
        }
    }

    TestCase {
        property var app: null

        function init(): void {
            // A temporary one would go before the pages that read it.
            app?.destroy();
            app = appComponent.createObject(root);
        }

        function opened(entry: string, fresh: bool): var {
            const page = createTemporaryObject(pageComponent, root, {
                app: app,
                entry: entry,
                fresh: fresh
            });
            waitForRendering(page);
            return page;
        }

        function fieldOf(page: var, path: string): var {
            return findChild(page, "fieldList").itemAtIndex(page.shown.findIndex(field => field.path === path));
        }

        function test_aNewEntryIsStagedOnceItHasWhatItNeeds(): void {
            const page = opened("users.users.carol", true);
            const stage = findChild(page, "stageEntry");
            compare(Object.keys(app.unstagedDrafts), ["option:users.users.carol.isNormalUser"]);
            verify(!stage.enabled);
            verify(findChild(page, "entryMissing").text.includes("uid"));

            fieldOf(page, "uid").edited({
                text: "7"
            });
            verify(stage.enabled);
            stage.clicked();
            compare(app.calls.filter(call => call.startsWith("stage")), ["stage users.users.carol.isNormalUser true  ", "stage users.users.carol.uid 7  "]);
            compare(app.unstagedDrafts, {});
            compare(findChild(fieldOf(page, "uid"), "fieldState").text, "staged");
        }

        function test_aWrongValueStagesNothing(): void {
            const page = opened("users.users.alice", false);
            fieldOf(page, "uid").edited({
                text: "7"
            });
            fieldOf(page, "password").edited({
                text: "bad"
            });
            findChild(page, "stageEntry").clicked();
            compare(app.calls.filter(call => call.startsWith("stage")), []);
            verify(findChild(page, "entryProblem").text.includes("password: refused"));

            findChild(page, "discardFields").clicked();
            compare(app.unstagedDrafts, {});
            verify(!findChild(page, "entryProblem").visible);
            verify(!findChild(page, "stageEntry").enabled);
        }

        function test_anEmptyEntryCanBeStaged(): void {
            app.options.fields = app.options.fields.filter(field => field.group === "other");
            const page = opened("users.users.carol", true);
            compare(findChild(page, "stageEntry").text, "Stage Empty Entry");
            findChild(page, "stageEntry").clicked();
            verify(app.calls.includes("empty users.users.carol"));
        }

        function test_typedTextMovesToTheChosenScope(): void {
            const page = opened("users.users.alice", false);
            fieldOf(page, "uid").edited({
                text: "7"
            });
            page.chooseScope("travel", "");
            compare(Object.keys(app.unstagedDrafts), ["specialisation:travel:option:users.users.alice.uid"]);
            compare(fieldOf(page, "uid").text, "7");
            page.chooseScope("", "alpha");
            findChild(page, "stageEntry").clicked();
            verify(app.calls.includes("stage users.users.alice.uid 7  alpha"));
        }

        function saved(hosts: var): void {
            for (const path of Object.keys(hosts)) {
                app.changes.staged["users.users.alice." + path] = "1";
                app.changes.hosts["users.users.alice." + path] = hosts[path];
            }
            app.changes.revision++;
        }

        function test_theFormOpensForTheHostOfTheEntry(): void {
            saved({
                uid: "laptop"
            });
            const page = opened("users.users.alice", false);
            const scope = findChild(page, "scopeBox");
            compare(scope.currentValue, "laptop");
            fieldOf(page, "password").edited({
                text: "x"
            });
            compare(app.unstagedDrafts["option:users.users.alice.password"].host, "laptop");

            scope.choose("");
            compare(scope.currentValue, "");
            compare(app.unstagedDrafts["option:users.users.alice.uid"].host, "");
            findChild(page, "stageEntry").clicked();
            verify(app.calls.includes("stage users.users.alice.uid 1  "));
            verify(app.calls.includes("stage users.users.alice.password x  "));
        }

        function test_differentHostsStayUntilOneIsChosen(): void {
            saved({
                uid: "laptop",
                password: ""
            });
            const page = opened("users.users.alice", false);
            const scope = findChild(page, "scopeBox");
            compare(scope.displayText, "Different for each option");
            fieldOf(page, "uid").edited({
                text: "7"
            });
            compare(app.unstagedDrafts["option:users.users.alice.uid"].host, "laptop");
            compare(scope.displayText, "Different for each option");

            scope.choose("");
            compare(app.unstagedDrafts["option:users.users.alice.uid"].host, "");
            compare(app.unstagedDrafts["option:users.users.alice.uid"].text, "7");
            compare(scope.currentValue, "");
            findChild(page, "discardFields").clicked();
            compare(scope.displayText, "Different for each option");
        }

        function test_aHomeOnItsOwnHasNoHosts(): void {
            app.changes.hostScope = false;
            const page = opened("users.users.alice", false);
            wait(0);
            verify(!findChild(page, "entryScope").visible);
            verify(!app.calls.includes("evaluate networking.hostName"));
        }

        function test_everyProblemHasItsOwnLine(): void {
            const page = opened("users.users.alice", false);
            for (const path of ["uid", "password"])
                fieldOf(page, path).edited({
                    text: "bad"
                });
            findChild(page, "stageEntry").clicked();
            verify(findChild(page, "entryProblem").text.includes("uid: refused<br>"));
        }

        function test_theOtherOptionsAreOneClickOrASearchAway(): void {
            const page = opened("users.users.alice", false);
            const paths = () => page.shown.map(field => field.path);
            compare(paths(), ["uid", "isNormalUser", "password"]);

            findChild(page, "fieldSearch").queryCommitted("KEY");
            compare(paths(), ["keys"]);
            verify(findChild(fieldOf(page, "keys"), "nestedEntries").visible);

            findChild(page, "fieldSearch").queryCommitted("");
            findChild(page, "showAllFields").clicked();
            compare(paths().length, 4);
        }

        function test_aFieldExplainsItself(): void {
            const page = opened("users.users.alice", false);
            const field = fieldOf(page, "password");
            verify(findChild(field, "secretWarning").visible);
            verify(findChild(field, "secretWarning").text.includes("hashedPasswordFile"));
            verify(!findChild(fieldOf(page, "uid"), "secretWarning").visible);
            compare(findChild(field, "fieldDetails"), null);

            findChild(field, "expandField").clicked();
            compare(findChild(field, "fieldDescription").text, "All about password");
            findChild(field, "fieldMode").picked("expression");
            compare(app.unstagedDrafts["option:users.users.alice.password"].mode, "expression");
            verify(findChild(findChild(field, "fieldEditor"), "area").visible);
        }

        function test_onlyKnownEntriesAreEvaluated(): void {
            opened("users.users.carol", true);
            wait(0);
            verify(!app.calls.includes("evaluate users.users.carol.uid"));

            opened("users.users.alice", false);
            tryVerify(() => app.calls.includes("evaluate users.users.alice.uid"));
            verify(!app.calls.includes("evaluate users.users.alice.keys"));
        }

        function test_aLabelReplacesTheDevice(): void {
            const fields = ["device", "fsType", "label"].map(path => ({
                        name: path,
                        path: path,
                        group: path === "label" ? "other" : "required"
                    }));
            const missing = known => Form.missing(fields, name => known.includes(name)).map(field => field.path);
            compare(missing([]), ["device", "fsType"]);
            compare(missing(["label"]), ["fsType"]);
            compare(missing(["device", "fsType"]), []);
        }

        name: "EntryPage"
        when: windowShown
    }
}
