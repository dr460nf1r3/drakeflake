import QtQuick
import QtTest

import "../src/qml/pages/history"

Item {
    id: root

    property var asked: []

    width: 800
    height: 600

    FakeModel {
        id: fakeModel

        property var revisions: fakeModel.like("revisions", {
            known: true,
            commits: []
        })
        property var comparison: null
        property bool comparing: false
        property string comparison_error: ""
        property int loads: 0

        function load_revisions(): void {
            fakeModel.loads++;
        }

        function compare(from: string, to: string): void {
            root.asked = [from, to];
        }

        of: "GenerationsModel"
        helpers: ["loads"]
    }

    FakeApp {
        id: fakeApp

        generationsModel: fakeModel

        systemModel: FakeModel {
            property bool target_ready: true
            property bool running: false
            property var home_users: like("home_users", ["alice", "bob"])
            property string selected: ""

            function select_home_user(user: string): void {
                fakeApp.systemModel.selected = user;
            }

            of: "SystemModel"
            helpers: ["selected"]
        }
    }

    Component {
        id: pageComponent

        ComparePage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    TestCase {
        function show(properties: var): var {
            const page = createTemporaryObject(pageComponent, root, properties);
            verify(page !== null);
            return page;
        }

        function commit(hash: string, date: int): var {
            return {
                hash: hash,
                date: date,
                subject: "subject of " + hash
            };
        }

        function init(): void {
            fakeModel.revisions = {
                known: true,
                commits: [commit("cc", 300), commit("bb", 200), commit("aa", 100)]
            };
            fakeModel.comparison = null;
            fakeApp.shown = [];
        }

        function test_starts_with_the_commit_of_the_entry_data(): var {
            return [
                {
                    tag: "between two commits",
                    saved: 250,
                    from: "bb"
                },
                {
                    tag: "in the second of its own commit",
                    saved: 200,
                    from: "aa"
                },
                {
                    tag: "before the first commit",
                    saved: 50,
                    from: "aa"
                },
                {
                    tag: "without an entry",
                    saved: 0,
                    from: "bb"
                }
            ];
        }

        function test_starts_with_the_commit_of_the_entry(data: var): void {
            root.asked = [];
            const page = show({
                saved: data.saved
            });

            compare(page.from, data.from);
            wait(0);
            compare(root.asked, data.saved > 0 ? [data.from, "now"] : []);
            page.actions[0].trigger();
            compare(root.asked, [data.from, "now"]);
        }

        function test_an_older_list_starts_no_comparison(): void {
            root.asked = [];
            const known = fakeModel.revisions.commits;
            fakeModel.revisions = {
                known: false,
                commits: known.slice(1)
            };
            show({
                saved: 250
            });
            wait(0);
            compare(root.asked, []);

            fakeModel.revisions = {
                known: true,
                commits: known
            };
            tryCompare(root, "asked", ["bb", "now"]);
        }

        function test_no_commits(): void {
            fakeModel.revisions = {
                known: true,
                commits: []
            };
            const page = show({});

            verify(!page.actions[0].enabled);
            compare(findChild(page, "compareHint").text, "No commits to compare");
        }

        function test_a_result_shows_only_for_its_commits(): void {
            fakeModel.comparison = {
                from: "bb",
                to: "now",
                unread: ["bob"],
                skipped: 0,
                rows: [
                    {
                        name: "services.a",
                        kind: "changed",
                        lines: ["1 → 2"],
                        more: 3
                    }
                ]
            };
            const page = show({});
            const list = findChild(page, "compareList");

            compare(list.count, 1);
            verify(findChild(page, "compareUnread").visible);

            tryVerify(() => list.itemAtIndex(0) !== null);
            list.itemAtIndex(0).clicked();
            compare(fakeApp.shownOf("option"), ["services.a"]);

            page.pickedFrom = "aa";
            compare(list.count, 0);
            verify(!findChild(page, "compareUnread").visible);
        }

        function test_whatWasLeftOutIsNotCalledEqual_data(): var {
            return [
                {
                    tag: "nothing",
                    skipped: 0,
                    hint: "Every option has the same value"
                },
                {
                    tag: "an option",
                    skipped: 1,
                    hint: "Every compared option has the same value"
                }
            ];
        }

        function test_whatWasLeftOutIsNotCalledEqual(data: var): void {
            fakeModel.comparison = {
                from: "bb",
                to: "now",
                unread: [],
                skipped: data.skipped,
                rows: []
            };
            const page = show({});
            compare(findChild(page, "compareHint").text, data.hint);
            compare(findChild(page, "compareSkipped").visible, data.skipped > 0);
        }

        function test_anErrorBelongsToTheComparedCommits(): void {
            fakeModel.comparison_error = "broken";
            const page = show({});
            const error = findChild(page, "compareError");
            verify(error.visible);
            findChild(page, "compareFrom").picked("aa");
            verify(!error.visible);
            page.actions[0].trigger();
            verify(error.visible);
            fakeModel.comparison_error = "";
        }

        function test_aSaveReadsTheCommitsAgain(): void {
            const page = show({});
            const before = fakeModel.loads;
            fakeApp.systemModel.running = true;
            compare(fakeModel.loads, before);
            fakeApp.systemModel.running = false;
            tryCompare(fakeModel, "loads", before + 1);
        }

        function test_aRowOfAnotherUserSelectsThatUser(): void {
            fakeModel.comparison = {
                from: "bb",
                to: "now",
                unread: [],
                skipped: 0,
                rows: [
                    {
                        name: "home-manager.users.bob.programs.git.enable",
                        kind: "changed",
                        lines: ["1 → 2"],
                        more: 0
                    }
                ]
            };
            const list = findChild(show({}), "compareList");
            tryVerify(() => list.itemAtIndex(0) !== null);
            list.itemAtIndex(0).clicked();
            compare(fakeApp.systemModel.selected, "bob");
        }

        name: "ComparePage"
        when: windowShown
    }
}
