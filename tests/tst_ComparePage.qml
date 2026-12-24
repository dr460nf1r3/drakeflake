import QtQuick
import QtTest

import "../src/qml/pages/history"

Item {
    id: root

    property var asked: []
    property string opened: ""

    width: 800
    height: 600

    QtObject {
        id: fakeModel

        property var revisions: ({
                known: true,
                commits: []
            })
        property var comparison: null
        property bool comparing: false
        property string comparison_error: ""

        function load_revisions(): void {
        }

        function compare(from: string, to: string): void {
            root.asked = [from, to];
        }
    }

    QtObject {
        id: fakeApp

        readonly property var generationsModel: fakeModel
        readonly property var homeModel: null
        readonly property var pageStack: null
        readonly property bool vibrancy: false

        function showOption(name: string, source: var): void {
            root.opened = name;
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
            const page = show({
                saved: data.saved
            });

            compare(page.from, data.from);
            page.actions[0].trigger();
            compare(root.asked, [data.from, "now"]);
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
            compare(root.opened, "services.a");

            page.pickedFrom = "aa";
            compare(list.count, 0);
            verify(!findChild(page, "compareUnread").visible);
        }

        name: "ComparePage"
        when: windowShown
    }
}
