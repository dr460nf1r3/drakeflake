import QtQuick
import QtQuick.Controls as Controls
import QtTest

import "../src/qml/pages/entries"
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

        function test_entriesOfOwnFilesNameTheirFileInsteadOfARemoval(): void {
            const page = opened();
            const alice = rowOf(page, "alice");
            verify(findChild(alice, "locationLink").visible);
            verify(findChild(alice, "entryOwnHint").visible);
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
