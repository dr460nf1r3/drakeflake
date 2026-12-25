import QtQuick
import QtQuick.Controls as Controls
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/pages/entries"
import "../src/qml/pages/entries/own.js" as Own
import "../src/qml/pages/entries/rows.js" as Rows

Item {
    id: root

    function applicationWindow(): var {
        return {
            overlay: root.Controls.Overlay.overlay
        };
    }

    width: 900
    height: 900

    Component {
        id: appComponent

        FakeEntries {
        }
    }

    Component {
        id: pageComponent

        EntriesPage {
            options: app.optionModel
            parentName: "users.users"
            anchors.fill: parent
        }
    }

    QtObject {
        id: fakeStack

        property var pushed: []

        function push(page: var): void {
            fakeStack.pushed = fakeStack.pushed.concat([page]);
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
        }

        function opened(): var {
            const page = createTemporaryObject(pageComponent, root, {
                app: app
            });
            waitForRendering(page);
            return page;
        }

        function labels(page: var): var {
            return page.shown.map(row => row.label);
        }

        function rowOf(page: var, label: string): var {
            const list = findChild(page, "entriesList");
            return list.itemAtIndex(page.shown.findIndex(row => row.label === label));
        }

        function test_entriesOfModulesAreHiddenUntilAsked(): void {
            const page = opened();
            compare(labels(page), ["alice", "bob"]);
            verify(findChild(page, "entriesSummary").text.includes("1 entry of a module"));

            findChild(page, "entriesFilter").picked(false);
            compare(labels(page), ["alice", "bob", "root"]);

            findChild(page, "entriesSearch").queryCommitted("ROO");
            compare(labels(page), ["root"]);
        }

        function test_theKeyboardOpensAnEntry(): void {
            const page = opened();
            const list = findChild(page, "entriesList");
            list.forceActiveFocus();
            keyClick(Qt.Key_Down);
            keyClick(Qt.Key_Down);
            keyClick(Qt.Key_Return);
            compare(fakeStack.pushed.map(each => each.entry), ["users.users.bob"]);
        }

        function look(key: string, entry: string, changed: var): void {
            const own = app.checkupModel;
            own.own_files = own.state({
                entries: {
                    [key]: {
                        [entry]: Object.assign({
                            files: [
                                {
                                    path: "/flake/users.nix",
                                    name: "users.nix",
                                    refusal: ""
                                }
                            ],
                            fields: {},
                            removal: "",
                            risk: "none"
                        }, changed)
                    }
                }
            });
        }

        function test_anEntryOfOwnFilesIsRemovedThereAfterAWarning_data(): var {
            return [
                {
                    tag: "user",
                    risk: "none",
                    type: Kirigami.MessageType.Warning,
                    text: "home folder stays"
                },
                {
                    tag: "own account",
                    risk: "user",
                    type: Kirigami.MessageType.Error,
                    text: "log in again"
                }
            ];
        }

        function test_anEntryOfOwnFilesIsRemovedThereAfterAWarning(data: var): void {
            const page = opened();
            const own = app.checkupModel;
            tryVerify(() => own.calls.length === 1);
            compare(own.calls[0], ["look_at_entries", "users.users", [
                    {
                        entry: "users.users.alice",
                        files: ["/flake/users.nix"]
                    }
                ]]);
            verify(!findChild(rowOf(page, "alice"), "removeOwnEntry").visible);

            look("users.users", "users.users.alice", {
                risk: data.risk
            });
            waitForRendering(page);
            verify(!findChild(rowOf(page, "bob"), "removeOwnEntry").visible);
            findChild(rowOf(page, "alice"), "removeOwnEntry").clicked();
            compare(own.calls.length, 1);

            const dialog = page.removeOwnDialog;
            tryVerify(() => dialog.opened);
            const warning = findChild(dialog.contentItem, "removeOwnWarning");
            compare(warning.type, data.type);
            verify(warning.text.includes(data.text), warning.text);
            dialog.customFooterActions[0].trigger();
            compare(own.calls.pop(), ["plan_entry", "remove",
                {
                    entry: "users.users.alice",
                    files: ["/flake/users.nix"]
                }
            ]);
            compare(fakeStack.pushed.length, 1);
        }

        function test_theWarningFitsTheEntry(): void {
            verify(Own.removalWarning("fileSystems", "mount", false).includes("may not boot"));
            verify(Own.removalWarning("fileSystems", "none", false).includes("next boot"));
            verify(Own.removalWarning("users.users", "none", true).includes("knownUsers"));
            compare(Own.removalWarning("services.nginx.virtualHosts", "none", false), "");
        }

        function test_anEntryThatHasToStaySaysWhy(): void {
            const page = opened();
            look("users.users", "users.users.alice", {
                removal: "users.nix: It is <b>computed</b>."
            });
            const alice = rowOf(page, "alice");
            verify(!findChild(alice, "removeOwnEntry").enabled);
            compare(findChild(alice, "entryOwnHint").text, "users.nix: It is <b>computed</b>.");
            compare(findChild(alice, "entryOwnHint").textFormat, Text.PlainText);
        }

        function test_entriesOfOwnFilesNameTheirFile(): void {
            const page = opened();
            const alice = rowOf(page, "alice");
            verify(findChild(alice, "locationLink").visible);
            verify(!findChild(alice, "removeEntry").visible);

            mouseClick(findChild(alice, "locationLink"));
            compare(app.calls, ["open /flake/users.nix:4"]);
        }

        function test_aRemovalThatLocksOutAsksFirst(): void {
            const page = opened();
            findChild(rowOf(page, "bob"), "removeEntry").clicked();
            compare(app.calls, ["remove users.users.bob"]);

            app.changes.rows = [Object.assign({}, app.changes.rows[0], {
                    risk: "user"
                })];
            app.changes.revision += 1;
            app.calls = [];
            waitForRendering(page);
            findChild(rowOf(page, "bob"), "removeEntry").clicked();
            compare(app.calls, []);

            const dialog = findChild(page, "removeEntryDialog");
            verify(dialog.opened || dialog.visible);
            verify(dialog.subtitle.includes("log in"));
            dialog.customFooterActions[0].trigger();
            compare(app.calls, ["remove users.users.bob"]);
        }

        function test_aFailedEvaluationLeavesThePageUsable(): void {
            app.options.state = "error";
            app.options.error = "broken <b>";
            app.options.rows = [];
            const page = opened();
            verify(findChild(page, "entriesError").visible);
            verify(findChild(page, "entriesError").text.includes("&lt;b&gt;"));
            compare(labels(page), ["bob"]);
        }

        function test_unreadEntriesAreRequestedOnce(): void {
            app.options.state = "unknown";
            opened();
            tryCompare(app, "calls", ["read users.users"]);
        }

        function test_aNameThatExistsIsRefused(): void {
            const page = opened();
            const dialog = page.newEntryDialog;
            dialog.show();

            dialog.text = "  ";
            verify(!dialog.customFooterActions[0].enabled);
            dialog.text = "root";
            verify(!dialog.customFooterActions[0].enabled);
            verify(dialog.exists);

            for (const name of ["a:b", "a b", "a/b", "a".repeat(32)]) {
                dialog.text = name;
                verify(!dialog.customFooterActions[0].enabled, name);
            }

            dialog.text = "a.b";
            verify(dialog.customFooterActions[0].enabled);
            dialog.submit();
            compare(fakeStack.pushed.length, 1);
            compare(fakeStack.pushed[0].entry, "users.users.\"a.b\"");
            verify(fakeStack.pushed[0].fresh);
        }

        function test_aDraftIsAnEntryUntilItIsDiscarded(): void {
            app.storeDraft("option:users.users.\"a.b\".uid", {
                name: "users.users.\"a.b\".uid",
                text: "1",
                specialisation: ""
            });
            const page = opened();
            compare(labels(page), ["a.b", "alice", "bob"]);

            findChild(rowOf(page, "a.b"), "discardEntry").clicked();
            compare(labels(page), ["alice", "bob"]);
            compare(app.unstagedDrafts, {});
        }

        function test_namesAreReadAsNixWritesThem_data(): var {
            return [
                {
                    tag: "plain",
                    name: "users.users.alice.shell",
                    entry: "users.users.alice",
                    label: "alice"
                },
                {
                    tag: "quoted",
                    name: "users.users.\"a.\\\"b\".x",
                    entry: "users.users.\"a.\\\"b\"",
                    label: "a.\"b"
                },
                {
                    tag: "other",
                    name: "users.usersExtra.x",
                    entry: "",
                    label: ""
                }
            ];
        }

        function test_namesAreReadAsNixWritesThem(data: var): void {
            compare(Rows.entryOf("users.users", data.name), data.entry);

            if (data.entry.length > 0)
                compare(Rows.labelOf("users.users", data.entry), data.label);
        }

        name: "EntriesPage"
        when: windowShown
    }
}
