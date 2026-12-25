import QtQuick
import QtQuick.Controls as Controls
import QtTest

import "../src/qml/pages/entries"
import "../src/qml/pages/entries/form.js" as Form
import "../src/qml/pages/entries/own.js" as Own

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

    QtObject {
        id: fakeStack

        property var pushed: []
        property var closed: []

        function push(page: var): void {
            fakeStack.pushed = fakeStack.pushed.concat([page]);
        }

        function removePage(page: var): void {
            fakeStack.closed = fakeStack.closed.concat([page]);
        }
    }

    TestCase {
        property var app: null

        function init(): void {
            // A temporary one would go before the pages that read it.
            app?.destroy();
            app = appComponent.createObject(root);
            app.pageStack = fakeStack;
        }

        function cleanup(): void {
            for (const page of fakeStack.pushed)
                page.destroy();
            fakeStack.pushed = [];
            fakeStack.closed = [];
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

        function look(changed: var): void {
            const own = app.checkupModel;
            const file = name => ({
                        path: "/flake/" + name,
                        name: name,
                        refusal: ""
                    });
            own.own_files = own.state({
                entries: {
                    "users.users.alice": {
                        "users.users.alice": Object.assign({
                            files: [file("users.nix"), file("more.nix")],
                            fields: {},
                            removal: "",
                            risk: "none"
                        }, changed)
                    }
                }
            });
        }

        function test_typedValuesGoToTheChosenFileAtOnce(): void {
            const page = opened("users.users.alice", false);
            const own = app.checkupModel;
            tryVerify(() => own.calls.length === 1);
            compare(own.calls[0][1], "users.users.alice");
            compare(own.calls[0][2][0].fields.map(field => field.name.split(".").pop()), ["uid", "isNormalUser", "password"]);
            const write = findChild(page, "writeEntry");
            verify(!write.visible);

            look({
                fields: {
                    "users.users.alice.uid": {
                        file: "users.nix",
                        input: "1",
                        refusal: ""
                    }
                }
            });
            verify(write.visible && !write.enabled);
            compare(findChild(fieldOf(page, "uid"), "ownField").text, "Set in users.nix");
            verify(!findChild(fieldOf(page, "password"), "ownField").visible);

            fieldOf(page, "uid").edited({
                text: "bad"
            });
            write.clicked();
            verify(findChild(page, "entryProblem").text.includes("uid: refused"));
            compare(own.calls.length, 1);

            fieldOf(page, "uid").edited({
                text: "7"
            });
            fieldOf(page, "password").edited({
                text: "x"
            });
            findChild(page, "ownFilePicker").picked("/flake/more.nix");
            write.clicked();
            compare(own.calls.pop(), ["plan_entry", "set",
                {
                    entry: "users.users.alice",
                    files: ["/flake/more.nix", "/flake/users.nix"],
                    fields: [
                        {
                            name: "users.users.alice.uid",
                            type: "string",
                            input: "7"
                        },
                        {
                            name: "users.users.alice.password",
                            type: "string",
                            input: "x"
                        }
                    ]
                }
            ]);
            compare(fakeStack.pushed.length, 1);

            own.own_files = own.state({
                written: ["users.users.alice.uid"],
                outcome: {
                    state: "done",
                    option: "",
                    detail: ""
                }
            });
            compare(Object.keys(app.unstagedDrafts), ["option:users.users.alice.password"]);
        }

        function test_aValueThatStaysOutOfTheFileSaysWhy(): void {
            const page = opened("users.users.alice", false);
            look({
                fields: {
                    "users.users.alice.uid": {
                        file: "users.nix",
                        input: "",
                        refusal: "It is <b>computed</b>."
                    }
                }
            });
            const refusals = findChild(page, "writeRefusals");
            fieldOf(page, "uid").edited({
                text: "7"
            });
            compare(findChild(fieldOf(page, "uid"), "ownField").text, "users.nix: It is <b>computed</b>.");
            compare(refusals.text, "uid: It is <b>computed</b>.");
            compare(refusals.textFormat, Text.PlainText);
            verify(!findChild(page, "writeEntry").enabled);

            const reason = change => {
                page.drop("users.users.alice.password");
                fieldOf(page, "password").edited(Object.assign({
                    text: "x"
                }, change));
                return refusals.text.split("password: ")[1] ?? "";
            };
            compare(reason({}), "");
            verify(findChild(page, "writeEntry").enabled);
            verify(reason({
                mode: "expression"
            }).includes("expression"));
            verify(reason({
                priority: "force"
            }).includes("priority"));
            verify(reason({
                host: "alpha"
            }).includes("one host"));
            app.changes.staged["users.users.alice.password"] = "y";
            app.changes.revision++;
            verify(reason({}).includes("staged change"));
        }

        function test_aMergedListStaysOutOfTheFile(): void {
            const draft = {
                name: "a.b",
                text: "x",
                mode: "typed",
                priority: "",
                host: "",
                specialisation: ""
            };
            const refusal = (own, merges) => Own.refusal(draft, {
                    state: ""
                }, {
                    merges: merges,
                    valueInput: "wheel\naudio"
                }, {
                    fields: {
                        "a.b": {
                            file: "a.nix",
                            input: own,
                            refusal: ""
                        }
                    }
                }, null);
            verify(refusal("wheel", true).includes("Other files"));
            compare(refusal("wheel\naudio", true), "");
            compare(refusal("wheel", false), "");

            const info = {
                merges: true,
                valueInput: "wheel",
                locations: [
                    {
                        file: "/nix/store/x.nix",
                        local: false
                    }
                ]
            };
            const unset = {
                fields: {}
            };
            const target = {
                refusal: ""
            };
            const setting = {
                state: ""
            };
            verify(Own.refusal(draft, setting, info, unset, target).includes("Other files"));
            info.locations = [];
            compare(Own.refusal(draft, setting, info, unset, target), "");
        }

        function test_theFormClosesWhenItsEntryIsGone(): void {
            const page = opened("users.users.alice", false);
            look({});
            findChild(page, "removeOwnEntry").clicked();
            tryVerify(() => findChild(page, "ownActions").removeDialog.opened);
            findChild(page, "ownActions").removeDialog.close();

            const own = app.checkupModel;
            own.own_files = own.state({
                written: ["users.users.alice"],
                outcome: {
                    state: "done",
                    option: "",
                    detail: ""
                }
            });
            compare(fakeStack.closed, [page]);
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
